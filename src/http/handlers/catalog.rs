use laravel::config::Section;
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::OpenLibrary;
use crate::services::open_library::{self, SearchError};

#[laravel::query]
pub struct CatalogQuery {
    #[validate(required, max_length(200))]
    q: String,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

pub async fn index(Query(query): Query<CatalogQuery>, config: Section<OpenLibrary>) -> laravel::Result<Response> {
    let response = match open_library::search(&config, &query.q, query.page).await {
        Ok(results) => Json(results).into_response(),
        Err(SearchError::RateLimited(seconds)) => Json(json!({"error": "rate_limited"}))
            .with_status(429)
            .with_header("retry-after", seconds.to_string()),
        Err(SearchError::Timeout) => Json(json!({"error": "timeout"})).with_status(504),
        Err(SearchError::Unavailable) => Json(json!({"error": "unavailable"})).with_status(502),
        Err(SearchError::Cache(error)) => return Err(error),
    };
    Ok(response)
}
