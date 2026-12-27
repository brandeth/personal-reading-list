use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::services::OpenLibrary;

const PAGE_SIZE: u64 = 24;
const REQUEST_SLOT: &str = "open-library:next-request";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPage {
    books: Vec<CatalogBook>,
    total: u64,
    has_more: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogBook {
    title: String,
    authors: Vec<String>,
    first_publish_year: Option<u64>,
    page_count: Option<u64>,
    cover_url: Option<String>,
    work_id: Option<String>,
}

pub enum SearchError {
    RateLimited(i64),
    Timeout,
    Unavailable,
    Cache(laravel::Error),
}

pub async fn search(config: &OpenLibrary, query: &str, page: u32) -> Result<SearchPage, SearchError> {
    let query = search_term(query);
    let digest = hex::encode(Sha256::digest(query.to_lowercase()));
    let key = format!("open-library:v1:{page}:{digest}");
    if let Some(results) = cache::get(&key).await.map_err(SearchError::Cache)? {
        return Ok(results);
    }

    let now = laravel::now().timestamp().as_second();
    if !cache::add(REQUEST_SLOT, now + 1, 1.second())
        .await
        .map_err(SearchError::Cache)?
    {
        let next: i64 = cache::get(REQUEST_SLOT)
            .await
            .map_err(SearchError::Cache)?
            .unwrap_or(now + 1);
        return Err(SearchError::RateLimited((next - now).max(1)));
    }

    let mut agent = format!("Bookshelf/{}", env!("CARGO_PKG_VERSION"));
    if let Some(contact) = config.contact.as_deref().filter(|value| !value.is_empty()) {
        agent.push_str(&format!(" ({contact})"));
    }
    let response = client::get("https://openlibrary.org/search.json")
        .header("user-agent", agent)
        .accept_json()
        .query(json!({
            "q": query, "page": page, "limit": PAGE_SIZE,
            "fields": "key,title,author_name,first_publish_year,number_of_pages_median,cover_i",
        }))
        .timeout(8.seconds())
        .await
        .map_err(|error| match error {
            client::Error::Connection(error) if error.is_timeout() => SearchError::Timeout,
            _ => SearchError::Unavailable,
        })?;

    match response.status().as_u16() {
        429 => {
            let wait = response
                .header("retry-after")
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(5)
                .clamp(1, 3600);
            let next = laravel::now().timestamp().as_second() + wait;
            cache::put(REQUEST_SLOT, next, wait.seconds())
                .await
                .map_err(SearchError::Cache)?;
            return Err(SearchError::RateLimited(wait));
        }
        408 | 504 => return Err(SearchError::Timeout),
        200 => (),
        _ => return Err(SearchError::Unavailable),
    }

    let body: Value = response.json().map_err(|_| SearchError::Unavailable)?;
    let results = search_page(&body, page).ok_or(SearchError::Unavailable)?;
    cache::put(&key, &results, 15.minutes())
        .await
        .map_err(SearchError::Cache)?;
    Ok(results)
}

fn search_term(query: &str) -> String {
    let compact = query.replace([' ', '-'], "").to_ascii_uppercase();
    let isbn = compact.strip_prefix("ISBN").unwrap_or(&compact).trim_start_matches(':');
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if (isbn.len() == 13 && digits(isbn)) || (isbn.len() == 10 && digits(isbn.strip_suffix('X').unwrap_or(isbn))) {
        return format!("isbn:{isbn}");
    }
    query.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn search_page(body: &Value, page: u32) -> Option<SearchPage> {
    let docs = body["docs"].as_array()?;
    let total = body["numFound"].as_u64().or_else(|| body["num_found"].as_u64())?;
    let books: Vec<_> = docs.iter().take(PAGE_SIZE as usize).filter_map(catalog_book).collect();
    let end = u64::from(page) * PAGE_SIZE;
    if books.is_empty() && (!docs.is_empty() || total > end - PAGE_SIZE) {
        return None;
    }
    Some(SearchPage {
        books,
        total,
        has_more: total > end,
    })
}

fn catalog_book(doc: &Value) -> Option<CatalogBook> {
    let title = doc["title"].as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let authors = doc["author_name"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    let positive = |field: &str| doc[field].as_u64().filter(|&value| value > 0);
    let work_id = doc["key"]
        .as_str()
        .map(|key| key.trim_start_matches("/works/"))
        .filter(|key| key.starts_with("OL") && key.ends_with('W') && key[2..key.len() - 1].parse::<u64>().is_ok())
        .map(str::to_owned);
    Some(CatalogBook {
        title: title.to_owned(),
        authors,
        first_publish_year: positive("first_publish_year"),
        page_count: positive("number_of_pages_median"),
        cover_url: positive("cover_i").map(|id| format!("https://covers.openlibrary.org/b/id/{id}-M.jpg")),
        work_id,
    })
}
