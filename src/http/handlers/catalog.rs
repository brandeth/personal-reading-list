use laravel::config::Section;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::OpenLibrary;
use crate::http::handlers::{entries, guest_library};
use crate::models::User;
use crate::services::open_library::{self, CatalogBook, SearchError};

#[laravel::query]
pub struct CatalogQuery {
    #[validate(required, max_length(200))]
    q: String,
    guest: Option<bool>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

pub async fn index(
    Query(query): Query<CatalogQuery>,
    config: Section<OpenLibrary>,
    session: Session,
    user: Option<Authenticated<User>>,
) -> laravel::Result<Response> {
    let response = match open_library::search(&config, &query.q, query.page).await {
        Ok(results) => {
            let saved = match user {
                Some(Authenticated(user)) if query.guest != Some(true) => entries::saved(&user, &results.books).await?,
                _ => guest_library::saved(&session, &results.books),
            };
            let books: Vec<_> = results
                .books
                .iter()
                .zip(saved)
                .map(|(book, saved)| book_props(book, &results.key, saved))
                .collect();
            Json(json!({"books": books, "total": results.total, "hasMore": results.has_more}))
                .with_header("cache-control", "private, no-store")
        }
        Err(SearchError::RateLimited(seconds)) => Json(json!({"error": "rate_limited"}))
            .with_status(429)
            .with_header("retry-after", seconds.to_string()),
        Err(SearchError::Timeout) => Json(json!({"error": "timeout"})).with_status(504),
        Err(SearchError::Unavailable) => Json(json!({"error": "unavailable"})).with_status(502),
        Err(SearchError::Cache(error)) => return Err(error),
    };
    Ok(response)
}

fn book_props(book: &CatalogBook, key: &str, saved: bool) -> Value {
    let metadata = &book.metadata;
    json!({
        "pageKey": key, "resultId": book.result_id(), "saved": saved,
        "title": metadata.title, "authors": metadata.contributors, "workId": metadata.source_work_id,
        "firstPublishYear": book.first_publish_year, "pageCount": metadata.page_count, "coverUrl": metadata.cover_url,
    })
}
