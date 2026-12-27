use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{LibraryEntry, Shelf, User};

#[laravel::query]
pub struct LibraryFilter {
    shelf: Option<u64>,
}

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<LibraryFilter>,
) -> laravel::Result<Page> {
    let shelves = Shelf::listing(&user).await?;
    let active = filter.shelf.filter(|id| shelves.iter().any(|s| s.id == *id));
    let mut entries = user
        .library_entries()
        .order_by(LibraryEntry::created_at.desc())
        .order_by(LibraryEntry::id.desc());
    if let Some(id) = active {
        entries = entries.filter(LibraryEntry::shelf_id.eq(id));
    }
    let books: Vec<_> = entries.get().await?.iter().map(book_props).collect();
    let shelves: Vec<_> = shelves
        .iter()
        .map(|s| {
            json!({
                "id": s.id,
                "name": s.name,
                "kind": s.default_kind,
                "count": s.library_entries.count(),
            })
        })
        .collect();

    Ok(inertia::render(
        "Library",
        props! {
            readerName => &user.name,
            shelves,
            activeShelf => active,
            books,
        },
    )
    .encrypt_history(true))
}

fn book_props(entry: &LibraryEntry) -> Value {
    let book = &entry.metadata_snapshot;
    json!({
        "id": entry.id,
        "shelfId": entry.shelf_id,
        "title": book.title,
        "author": book.contributors.join(", "),
        "genres": book.genres,
        "coverUrl": book.cover_url,
        "isbn13": book.isbn13,
        "isbn10": book.isbn10,
        "publishedDate": book.published_date,
        "publisher": book.publisher,
        "pageCount": book.page_count,
        "description": book.description,
        "added": entry.created_at.format("%Y-%m-%d"),
        "finished": entry.finished_on,
        "progress": null,
        "rating": entry.rating,
        "note": entry.note,
    })
}
