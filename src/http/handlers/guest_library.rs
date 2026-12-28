use std::collections::HashMap;
use std::sync::LazyLock;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http::handlers::{entries::AddBook, library};
use crate::models::{DefaultShelf, User};
use crate::services::open_library::CatalogBook;

const READING: u64 = 1;
const WANT: u64 = 2;
const READ: u64 = 3;
const FAVORITES: u64 = 4;
const INITIAL_SHELVES: [(u64, &str, Option<DefaultShelf>); 4] = [
    (READING, "Currently Reading", Some(DefaultShelf::CurrentlyReading)),
    (WANT, "Want to Read", Some(DefaultShelf::WantToRead)),
    (READ, "Read", Some(DefaultShelf::Read)),
    (FAVORITES, "Favorites", None),
];

static SAMPLE: LazyLock<Vec<SampleBook>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../database/seeders/guest-books.json"))
        .expect("invalid guest library fixture")
});

#[derive(Serialize, Deserialize)]
struct SampleBook {
    id: u64,
    shelf: String,
    #[serde(flatten)]
    fields: Value,
}

#[derive(Serialize, Deserialize)]
struct GuestShelf {
    id: u64,
    name: String,
    kind: Option<DefaultShelf>,
}

#[derive(Serialize, Deserialize)]
struct GuestLibrary {
    shelves: Vec<GuestShelf>,
    next_id: u64,
    moves: HashMap<u64, u64>,
    #[serde(default)]
    additions: Vec<SampleBook>,
    target: i32,
}

impl GuestLibrary {
    fn load(session: &Session) -> Self {
        session.get("guest_library").unwrap_or_else(|| Self {
            shelves: INITIAL_SHELVES
                .into_iter()
                .map(|(id, name, kind)| GuestShelf {
                    id,
                    name: name.to_owned(),
                    kind,
                })
                .collect(),
            next_id: FAVORITES + 1,
            moves: HashMap::new(),
            additions: Vec::new(),
            target: 24,
        })
    }

    fn save(self, session: &Session) -> Redirect {
        session.put("guest_library", self);
        Redirect::back()
    }

    fn books(&self) -> impl Iterator<Item = &SampleBook> {
        SAMPLE.iter().chain(&self.additions)
    }

    fn contains(&self, book: &CatalogBook) -> bool {
        self.books().any(|b| {
            let field = |key: &str| b.fields.get(key).and_then(Value::as_str);
            book.matches(
                field("workId"),
                field("editionId"),
                field("isbn13").or_else(|| field("isbn10")),
            )
        })
    }

    fn shelf_id(&self, book: &SampleBook) -> u64 {
        self.moves.get(&book.id).copied().unwrap_or_else(|| {
            INITIAL_SHELVES
                .iter()
                .find(|(_, name, _)| *name == book.shelf)
                .expect("unknown guest fixture shelf")
                .0
        })
    }

    fn custom_index(&self, id: u64) -> laravel::Result<usize> {
        let index = self.shelves.iter().position(|s| s.id == id).or_abort(404)?;
        laravel::abort_if(self.shelves[index].kind.is_some(), 403)?;
        Ok(index)
    }

    fn validate_name(&self, name: &str, except: Option<u64>) -> laravel::Result<()> {
        let normalized = name.to_lowercase();
        if normalized == "all books"
            || self
                .shelves
                .iter()
                .any(|s| Some(s.id) != except && s.name.to_lowercase() == normalized)
        {
            invalid!(name => "You already have a shelf with this name.");
        }
        Ok(())
    }
}

pub async fn index(session: Session, user: Option<Authenticated<User>>) -> Page {
    let library = GuestLibrary::load(&session);
    let mut counts = HashMap::new();
    let books: Vec<_> = library
        .books()
        .map(|book| {
            let id = library.shelf_id(book);
            let shelf = library.shelves.iter().find(|s| s.id == id).expect("missing demo shelf");
            *counts.entry(id).or_insert(0) += 1;
            let mut entry = book.fields.clone();
            entry["id"] = json!(book.id);
            entry["shelfId"] = json!(id);
            entry["shelf"] = json!(shelf.name);
            if id != READING {
                entry["progress"] = Value::Null;
            }
            entry
        })
        .collect();
    let shelves: Vec<_> = library
        .shelves
        .iter()
        .map(|s| {
            json!({
                "id": s.id, "name": s.name, "kind": s.kind, "count": counts.get(&s.id).copied().unwrap_or(0),
            })
        })
        .collect();

    inertia::render(
        "Library",
        props! {
            books,
            shelves,
            signedIn => user.is_some(),
            goal => json!({ "year": 2026, "target": library.target }),
        },
    )
    .encrypt_history(true)
}

pub(super) fn saved(session: &Session, books: &[CatalogBook]) -> Vec<bool> {
    let library = GuestLibrary::load(session);
    books.iter().map(|book| library.contains(book)).collect()
}

pub mod entries {
    use super::*;

    pub async fn store(session: Session, Valid(form): Valid<AddBook>) -> laravel::Result<Redirect> {
        let mut library = GuestLibrary::load(&session);
        if !library.shelves.iter().any(|s| s.id == form.shelf_id) {
            invalid!(shelf_id => "That shelf is unavailable. Choose another shelf.");
        }
        let book = form.selection().await?;
        if library.contains(&book) {
            invalid!(duplicate => "Already saved in your library.");
        }
        let id = library.books().map(|b| b.id).max().unwrap_or(0) + 1;
        let mut fields = library::metadata_props(&book.metadata);
        fields["added"] = json!(laravel::now().format("%Y-%m-%d"));
        library.additions.push(SampleBook {
            id,
            shelf: "Want to Read".to_owned(),
            fields,
        });
        library.moves.insert(id, form.shelf_id);
        Ok(library.save(&session))
    }
}

pub mod shelves {
    use super::*;

    #[laravel::input]
    #[validate(anyone)]
    pub struct ShelfName {
        #[validate(required, max_length(80))]
        name: String,
        original_name: Option<String>,
    }

    #[laravel::input]
    #[validate(anyone)]
    pub struct DeleteShelf {
        #[validate(accepted)]
        confirmed: bool,
        #[validate(required)]
        original_name: String,
    }

    pub async fn store(session: Session, Valid(form): Valid<ShelfName>) -> laravel::Result<Redirect> {
        let mut library = GuestLibrary::load(&session);
        library.validate_name(&form.name, None)?;
        library.shelves.push(GuestShelf {
            id: library.next_id,
            name: form.name,
            kind: None,
        });
        library.next_id += 1;
        Ok(library.save(&session))
    }

    pub async fn update(
        session: Session,
        Params(id): Params<u64>,
        Valid(form): Valid<ShelfName>,
    ) -> laravel::Result<Redirect> {
        let mut library = GuestLibrary::load(&session);
        let index = library.custom_index(id)?;
        if form.original_name.as_ref() != Some(&library.shelves[index].name) {
            invalid!(name => "This shelf was renamed. Check its new name and try again.");
        }
        library.validate_name(&form.name, Some(id))?;
        library.shelves[index].name = form.name;
        Ok(library.save(&session))
    }

    pub async fn destroy(
        session: Session,
        Params(id): Params<u64>,
        Valid(form): Valid<DeleteShelf>,
    ) -> laravel::Result<Redirect> {
        let mut library = GuestLibrary::load(&session);
        let index = library.custom_index(id)?;
        if form.original_name != library.shelves[index].name {
            invalid!(confirmed => "This shelf was renamed. Check its new name before deleting it.");
        }
        for book in SAMPLE.iter().chain(&library.additions) {
            if library.shelf_id(book) == id {
                library.moves.insert(book.id, WANT);
            }
        }
        library.shelves.remove(index);
        Ok(library.save(&session))
    }
}

pub mod shelf_order {
    use super::*;

    #[laravel::input]
    #[validate(anyone)]
    pub struct SwapShelves {
        first_id: u64,
        second_id: u64,
    }

    pub async fn update(session: Session, Valid(form): Valid<SwapShelves>) -> laravel::Result<Redirect> {
        let mut library = GuestLibrary::load(&session);
        let first = library.custom_index(form.first_id)?;
        let second = library.custom_index(form.second_id)?;
        if second != first + 1 {
            invalid!(first_id => "The shelf order has changed. Check the list and try again.");
        }
        library.shelves.swap(first, second);
        Ok(library.save(&session))
    }
}

pub mod entry_shelves {
    use super::*;

    #[laravel::input]
    #[validate(anyone)]
    pub struct MoveBook {
        from_shelf_id: u64,
        shelf_id: u64,
    }

    pub async fn update(
        session: Session,
        Params(id): Params<u64>,
        Valid(form): Valid<MoveBook>,
    ) -> laravel::Result<Redirect> {
        let mut library = GuestLibrary::load(&session);
        let book = library.books().find(|book| book.id == id).or_abort(404)?;
        if form.from_shelf_id != library.shelf_id(book) {
            invalid!(shelf_id => "This book has already moved. Check its shelf and try again.");
        }
        if !library.shelves.iter().any(|s| s.id == form.shelf_id) {
            invalid!(shelf_id => "That shelf is unavailable. Choose another shelf.");
        }
        library.moves.insert(id, form.shelf_id);
        Ok(library.save(&session))
    }
}

pub mod reading_goals {
    use super::*;

    #[laravel::input]
    #[validate(anyone)]
    pub struct SetGoal {
        #[validate(required, min_value(1))]
        target: i32,
    }

    pub async fn update(session: Session, Valid(form): Valid<SetGoal>) -> Redirect {
        let mut library = GuestLibrary::load(&session);
        library.target = form.target;
        library.save(&session)
    }
}
