use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::date;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{BookMetadata, LibraryEntry, ReadingGoal, Shelf, User};

const PAGE_SIZE: u64 = 24;

#[derive(Clone, Copy, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
enum Sort {
    #[default]
    Recent,
    Title,
    Author,
    Genre,
    DateRead,
    Rating,
}

#[laravel::query]
pub struct LibraryFilter {
    shelf: Option<String>,
    #[validate(max_length(200))]
    search: Option<String>,
    #[default]
    sort: Sort,
    genre: Option<String>,
    author: Option<String>,
    #[validate(min_value(1), max_value(5))]
    rating: Option<u8>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<LibraryFilter>,
) -> laravel::Result<Page> {
    let shelves = Shelf::listing(&user).await?;
    let active = filter
        .shelf
        .as_deref()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|id| shelves.iter().any(|s| s.id == *id));
    let (entries, overview, listing) = if filter.shelf.is_none() && filter.search.is_none() {
        let summary = overview(&user).await?;
        (previews(user.id).await?, Some(summary), None)
    } else {
        let (entries, listing) = shelf_page(&user, active, filter).await?;
        (entries, None, Some(listing))
    };
    let books: Vec<_> = entries.iter().map(book_props).collect();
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
            overview,
            listing,
        },
    )
    .encrypt_history(true))
}

async fn overview(user: &User) -> laravel::Result<Value> {
    let year = laravel::now().year();
    let finished = user
        .library_entries()
        .filter(LibraryEntry::finished_on.between(date(year, 1, 1), date(year, 12, 31)))
        .count()
        .await?;
    let target = ReadingGoal::query()
        .filter(ReadingGoal::user_id.eq(user.id) & ReadingGoal::year.eq(year))
        .value(ReadingGoal::target)
        .await?;

    Ok(json!({ "year": year, "finished": finished, "target": target }))
}

async fn previews(user_id: u64) -> laravel::Result<Vec<LibraryEntry>> {
    // A lateral limit uses the shelf index once per shelf in a single round trip.
    db::query!(
        "SELECT preview.* FROM shelves s
         CROSS JOIN LATERAL (
             SELECT * FROM library_entries
             WHERE user_id = s.user_id AND shelf_id = s.id
             ORDER BY created_at DESC, id DESC LIMIT 6
         ) preview
         WHERE s.user_id = {user_id}
         ORDER BY preview.shelf_id, preview.created_at DESC, preview.id DESC"
    )
    .select_as::<LibraryEntry>()
    .await
}

async fn shelf_page(
    user: &User,
    shelf: Option<u64>,
    filter: LibraryFilter,
) -> laravel::Result<(Vec<LibraryEntry>, Value)> {
    let mut entries = user.library_entries();
    if let Some(id) = shelf {
        entries = entries.filter(LibraryEntry::shelf_id.eq(id));
    }
    if let Some(search) = &filter.search {
        entries = entries.filter(db::raw!(
            "(strpos(lower(metadata_snapshot ->> 'title'), lower({search})) > 0
              OR strpos(lower(note), lower({search})) > 0
              OR strpos(lower(metadata_snapshot ->> 'isbn10'), lower({search})) > 0
              OR strpos(metadata_snapshot ->> 'isbn13', {search}) > 0
              OR EXISTS (SELECT FROM jsonb_array_elements_text(metadata_snapshot -> 'contributors') a
                         WHERE strpos(lower(a), lower({search})) > 0))"
        ));
    }
    if let Some(rating) = filter.rating {
        entries = entries.filter(LibraryEntry::rating.eq(rating));
    }
    if let Some(genre) = &filter.genre {
        entries = entries.filter(db::raw!(
            "EXISTS (SELECT FROM jsonb_array_elements_text(metadata_snapshot -> 'genres') g
             WHERE strpos(lower(g), lower({genre})) > 0)"
        ));
    }
    if let Some(author) = &filter.author {
        entries = entries.filter(db::raw!(
            "EXISTS (SELECT FROM jsonb_array_elements_text(metadata_snapshot -> 'contributors') a
             WHERE strpos(lower(a), lower({author})) > 0)"
        ));
    }

    let total = entries.clone().count().await?;
    let pages = total.div_ceil(PAGE_SIZE).max(1);
    let page = u64::from(filter.page).min(pages);
    let ordered = match filter.sort {
        Sort::Recent => entries.order_by(LibraryEntry::created_at.desc()),
        Sort::Title => entries.order_by(db::raw!("lower(metadata_snapshot ->> 'title')")),
        Sort::Author => entries.order_by(db::raw!("lower(metadata_snapshot -> 'contributors' ->> 0)")),
        Sort::Genre => entries.order_by(db::raw!("lower(metadata_snapshot -> 'genres' ->> 0)")),
        Sort::DateRead => entries
            .order_by(db::raw!("finished_on IS NULL"))
            .order_by(LibraryEntry::finished_on.desc()),
        Sort::Rating => entries
            .order_by(db::raw!("rating IS NULL"))
            .order_by(LibraryEntry::rating.desc()),
    };
    let books = ordered
        .order_by(LibraryEntry::id.desc())
        .for_page(page, PAGE_SIZE)
        .get()
        .await?;
    let listing = json!({
        "search": filter.search,
        "total": total, "pages": pages, "page": page,
        "sort": filter.sort, "genre": filter.genre, "author": filter.author, "rating": filter.rating,
    });
    Ok((books, listing))
}

fn book_props(entry: &LibraryEntry) -> Value {
    let mut props = metadata_props(&entry.metadata_snapshot);
    props["id"] = json!(entry.id);
    props["shelfId"] = json!(entry.shelf_id);
    props["added"] = json!(entry.created_at.format("%Y-%m-%d"));
    props["finished"] = json!(entry.finished_on);
    props["rating"] = json!(entry.rating);
    props["note"] = json!(entry.note);
    props
}

pub(super) fn metadata_props(book: &BookMetadata) -> Value {
    json!({
        "workId": book.source_work_id,
        "editionId": book.source_edition_id,
        "title": book.title,
        "author": if book.contributors.is_empty() { "Unknown author".to_owned() } else { book.contributors.join(", ") },
        "genres": book.genres,
        "coverUrl": book.cover_url,
        "isbn13": book.isbn13,
        "isbn10": book.isbn10,
        "publishedDate": book.published_date,
        "publisher": book.publisher,
        "pageCount": book.page_count,
        "description": book.description,
        "finished": null,
        "progress": null,
        "rating": null,
        "note": null,
    })
}
