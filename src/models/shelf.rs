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
