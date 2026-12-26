use laravel::db::{self, Json};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::LibraryEntry;

#[model]
pub struct Book {
    pub id: u64,
    #[embed(prefix = "")]
    pub metadata: BookMetadata,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub library_entries: HasMany<LibraryEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Embed)]
pub struct BookMetadata {
    pub source_work_id: Option<String>,
    pub source_edition_id: Option<String>,
    pub title: String,
    pub contributors: Json<Vec<String>>,
    pub isbn10: Option<String>,
    pub isbn13: Option<String>,
    pub cover_url: Option<String>,
    pub publisher: Option<String>,
    pub description: Option<String>,
    pub page_count: Option<u32>,
    pub genres: Json<Vec<String>>,
    pub published_date: Option<String>,
}

#[factory(Book)]
pub struct BookFactory;

impl BookFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Book> {
        let metadata = BookMetadata {
            title: fake.sentence(),
            contributors: Json(vec![fake.name()]),
            ..Default::default()
        };

        create!(Book { metadata })
    }
}
