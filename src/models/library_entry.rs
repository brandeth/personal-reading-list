use laravel::db::Json;
use laravel::model::{BelongsTo, create, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Book, BookMetadata, Shelf, User};

#[model]
pub struct LibraryEntry {
    pub id: u64,
    pub user_id: u64,
    pub book_id: u64,
    pub shelf_id: u64,
    pub metadata_snapshot: Json<BookMetadata>,
    pub finished_on: Option<Date>,
    pub rating: Option<u8>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub book: BelongsTo<Book>,
    #[belongs_to]
    pub shelf: BelongsTo<Shelf>,
}

impl LibraryEntry {
    pub async fn add(user: &User, book: &Book, shelf: &Shelf) -> laravel::Result<Self> {
        create!(LibraryEntry {
            user,
            book,
            shelf,
            metadata_snapshot: &book.metadata,
        })
        .await
    }
}
