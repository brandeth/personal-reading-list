use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Book, LibraryEntry, Shelf, User};
use crate::services::open_library::{self, CatalogBook};

#[laravel::input]
#[validate(anyone)]
pub struct AddBook {
    #[validate(required, max_length(64))]
    page_key: String,
    #[validate(required, max_length(64))]
    result_id: String,
    pub shelf_id: u64,
}

impl AddBook {
    pub async fn selection(&self) -> laravel::Result<CatalogBook> {
        let Some(book) = open_library::selection(&self.page_key, &self.result_id).await? else {
            invalid!(result_id => "This result is unavailable. Search again to refresh it.");
        };
        Ok(book)
    }
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<AddBook>) -> laravel::Result<Redirect> {
    let selected = form.selection().await?;
    db::transaction(async |_| {
        let shelves = Shelf::lock_for_reader(&user).await?;
        let Some(shelf) = shelves.iter().find(|s| s.id == form.shelf_id) else {
            invalid!(shelf_id => "That shelf is unavailable. Choose another shelf.");
        };
        if saved(&user, std::slice::from_ref(&selected)).await?[0] {
            invalid!(duplicate => "Already saved in your library.");
        }

        let metadata = &selected.metadata;
        let work = &metadata.source_work_id;
        let edition = &metadata.source_edition_id;
        let isbn = &metadata.isbn13;
        let book = Book::first_or_create(
            db::raw!(
                "source_work_id = {work} OR source_edition_id = {edition}
                OR (source_work_id IS NULL AND isbn13 = {isbn} AND {work}::text IS NULL)"
            ),
            create!(Book {
                metadata: metadata.clone()
            }),
        )
        .await?;
        if work.is_some() && book.metadata.source_work_id.is_some() && work != &book.metadata.source_work_id {
            invalid!(result_id => "The edition does not match this work. Try another result.");
        }
        create!(LibraryEntry {
            user: &user,
            book: &book,
            shelf,
            metadata_snapshot: metadata
        })
        .await?;
        Ok(Redirect::back())
    })
    .await
}

pub(super) async fn saved(user: &User, books: &[CatalogBook]) -> laravel::Result<Vec<bool>> {
    let ids: Vec<_> = books.iter().flat_map(CatalogBook::identifiers).collect();
    if ids.is_empty() {
        return Ok(vec![false; books.len()]);
    }

    // An entry can snapshot a different edition from the shared book.
    let reader = user.id;
    let entries = db::query!(
        "WITH ids AS (SELECT jsonb_array_elements_text({ids}::jsonb))
         SELECT saved.*
         FROM library_entries e JOIN books b ON b.id = e.book_id
         CROSS JOIN LATERAL (VALUES
             (b.source_work_id, b.source_edition_id, COALESCE(b.isbn13, b.isbn10)),
             (COALESCE(e.metadata_snapshot ->> 'source_work_id', b.source_work_id),
              e.metadata_snapshot ->> 'source_edition_id',
              COALESCE(e.metadata_snapshot ->> 'isbn13', e.metadata_snapshot ->> 'isbn10'))
         ) AS saved(work, edition, isbn)
         WHERE e.user_id = {reader} AND (
             saved.work IN (SELECT * FROM ids) OR saved.edition IN (SELECT * FROM ids)
             OR saved.isbn IN (SELECT * FROM ids)
         )"
    )
    .select_as::<SavedBook>()
    .await?;

    Ok(books
        .iter()
        .map(|book| {
            entries
                .iter()
                .any(|entry| book.matches(entry.work.as_deref(), entry.edition.as_deref(), entry.isbn.as_deref()))
        })
        .collect())
}

#[derive(db::FromRow)]
struct SavedBook {
    work: Option<String>,
    edition: Option<String>,
    isbn: Option<String>,
}
