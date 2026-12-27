use laravel::auth::policy;
use laravel::db;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{LibraryEntry, User};

#[model(table = "shelves")]
pub struct Shelf {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub default_kind: Option<DefaultShelf>,
    pub position: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub library_entries: HasMany<LibraryEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DefaultShelf {
    WantToRead,
    CurrentlyReading,
    Read,
}

const DEFAULTS: [(DefaultShelf, &str); 3] = [
    (DefaultShelf::CurrentlyReading, "Currently Reading"),
    (DefaultShelf::WantToRead, "Want to Read"),
    (DefaultShelf::Read, "Read"),
];

impl Shelf {
    pub async fn listing(user: &User) -> laravel::Result<Vec<Self>> {
        let mut shelves = user.shelves().with_count(Self::library_entries).get().await?;
        if shelves.iter().filter(|s| s.default_kind.is_some()).count() < DEFAULTS.len() {
            db::transaction(async |_| Self::lock_for_reader(user).await).await?;
            shelves = user.shelves().with_count(Self::library_entries).get().await?;
        }
        Self::sort(&mut shelves);
        Ok(shelves)
    }

    // Lock the owner first so even two requests for a library with no shelves serialize.
    pub async fn lock_for_reader(user: &User) -> laravel::Result<Vec<Self>> {
        User::query()
            .filter(User::id.eq(user.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let mut shelves = user.shelves().get().await?;
        for (position, (kind, name)) in DEFAULTS.into_iter().enumerate() {
            if !shelves.iter().any(|s| s.default_kind == Some(kind)) {
                shelves.push(
                    create!(Shelf {
                        user,
                        name,
                        default_kind: kind,
                        position: position as u32,
                    })
                    .await?,
                );
            }
        }
        Self::sort(&mut shelves);
        Ok(shelves)
    }

    fn sort(shelves: &mut [Self]) {
        shelves.sort_by_key(|s| (s.default_kind.is_none(), s.position, s.id));
    }
}

pub struct ShelfPolicy;

#[policy]
impl ShelfPolicy {
    pub fn manage(user: &User, shelf: &Shelf) -> bool {
        user.id == shelf.user_id && shelf.default_kind.is_none()
    }
}

#[factory(Shelf)]
pub struct ShelfFactory;

impl ShelfFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Shelf> {
        create!(Shelf {
            user: User::factory(),
            name: fake.word(),
            position: 0,
        })
    }
}
