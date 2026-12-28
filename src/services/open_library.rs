use std::collections::HashSet;

use laravel::cache;
use laravel::db::Json;
use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::services::OpenLibrary;
use crate::models::BookMetadata;

const PAGE_SIZE: u64 = 24;
const REQUEST_SLOT: &str = "open-library:next-request";

#[derive(Serialize, Deserialize)]
pub struct SearchPage {
    pub key: String,
    pub books: Vec<CatalogBook>,
    pub total: u64,
    pub has_more: bool,
}

#[derive(Serialize, Deserialize)]
pub struct CatalogBook {
    pub metadata: BookMetadata,
    pub first_publish_year: Option<u64>,
    editions: HashSet<String>,
    isbns: HashSet<String>,
}

impl CatalogBook {
    pub fn matches(&self, work: Option<&str>, edition: Option<&str>, isbn: Option<&str>) -> bool {
        if let (Some(id), Some(other)) = (&self.metadata.source_work_id, work) {
            return id == other;
        }
        edition.is_some_and(|id| self.editions.contains(id)) || isbn.is_some_and(|value| self.isbns.contains(value))
    }

    pub fn identifiers(&self) -> impl Iterator<Item = &String> {
        self.metadata
            .source_work_id
            .iter()
            .chain(&self.editions)
            .chain(&self.isbns)
    }

    pub fn result_id(&self) -> Option<String> {
        let book = &self.metadata;
        if book.source_work_id.is_none() && book.source_edition_id.is_none() && book.isbn13.is_none() {
            return None;
        }
        let snapshot = serde_json::to_vec(book).expect("serializable book metadata");
        Some(hex::encode(Sha256::digest(snapshot)))
    }
}

pub async fn selection(key: &str, result: &str) -> laravel::Result<Option<CatalogBook>> {
    if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Ok(None);
    }
    let page: Option<SearchPage> = cache::get(&cache_key(key)).await?;
    Ok(page.and_then(|p| p.books.into_iter().find(|b| b.result_id().as_deref() == Some(result))))
}

fn cache_key(digest: &str) -> String {
    format!("open-library:v3:{digest}")
}

pub enum SearchError {
    RateLimited(i64),
    Timeout,
    Unavailable,
    Cache(laravel::Error),
}

pub async fn search(config: &OpenLibrary, query: &str, page: u32) -> Result<SearchPage, SearchError> {
    let query = search_term(query);
    let digest = hex::encode(Sha256::digest(format!("{page}:{}", query.to_lowercase())));
    let key = cache_key(&digest);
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
            "fields": "key,title,author_name,first_publish_year,number_of_pages_median,cover_i,isbn,edition_key,editions,editions.key,editions.isbn,editions.publisher,editions.publish_date",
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
    let results = search_page(&body, page, digest).ok_or(SearchError::Unavailable)?;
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

fn search_page(body: &Value, page: u32, key: String) -> Option<SearchPage> {
    let docs = body["docs"].as_array()?;
    let total = body["numFound"].as_u64().or_else(|| body["num_found"].as_u64())?;
    let mut seen = HashSet::new();
    let books: Vec<_> = docs
        .iter()
        .take(PAGE_SIZE as usize)
        .filter_map(catalog_book)
        .filter(|b| {
            b.metadata
                .source_work_id
                .as_ref()
                .is_none_or(|id| seen.insert(id.clone()))
        })
        .collect();
    let end = u64::from(page) * PAGE_SIZE;
    if books.is_empty() && (!docs.is_empty() || total > end - PAGE_SIZE) {
        return None;
    }
    Some(SearchPage {
        key,
        books,
        total,
        has_more: total > end,
    })
}

fn identifier(value: &Value, prefix: &str, suffix: char) -> Option<String> {
    let key = value.as_str()?.trim();
    let key = key.strip_prefix(prefix).unwrap_or(key);
    let digits = key.strip_prefix("OL")?.strip_suffix(suffix)?;
    (digits.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<u64>().ok()? > 0).then(|| key.to_owned())
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.contains('\0'))
}

fn catalog_book(doc: &Value) -> Option<CatalogBook> {
    let title = doc["title"].as_str()?.trim();
    if title.is_empty() || title.contains('\0') {
        return None;
    }
    let edition = &doc["editions"]["docs"][0];
    let mut editions = std::iter::once(&edition["key"])
        .chain(doc["edition_key"].as_array().into_iter().flatten())
        .filter_map(|key| identifier(key, "/books/", 'M'))
        .peekable();
    let edition_id = editions.peek().cloned();
    let mut isbns = strings(&edition["isbn"])
        .chain(strings(&doc["isbn"]))
        .filter_map(normalize_isbn)
        .peekable();
    let isbn13 = isbns.peek().cloned();
    let isbns = isbns.flat_map(|isbn| [isbn10(&isbn), Some(isbn)]).flatten().collect();
    let positive = |field: &str| doc[field].as_u64().filter(|&value| value > 0);
    let first_publish_year = positive("first_publish_year").filter(|&year| year <= 9999);
    let metadata = BookMetadata {
        source_work_id: identifier(&doc["key"], "/works/", 'W'),
        source_edition_id: edition_id,
        title: title.to_owned(),
        contributors: Json(strings(&doc["author_name"]).map(str::to_owned).collect()),
        isbn10: isbn13.as_deref().and_then(isbn10),
        isbn13,
        cover_url: positive("cover_i").map(|id| format!("https://covers.openlibrary.org/b/id/{id}-M.jpg")),
        page_count: positive("number_of_pages_median")
            .filter(|&n| n <= i32::MAX as u64)
            .map(|n| n as u32),
        published_date: strings(&edition["publish_date"])
            .find(|s| s.len() <= 255)
            .map(str::to_owned)
            .or_else(|| first_publish_year.map(|year| year.to_string())),
        publisher: strings(&edition["publisher"]).next().map(str::to_owned),
        ..Default::default()
    };
    Some(CatalogBook {
        metadata,
        first_publish_year,
        editions: editions.collect(),
        isbns,
    })
}

fn normalize_isbn(input: &str) -> Option<String> {
    let isbn = input.replace([' ', '-'], "").to_ascii_uppercase();
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let base = match isbn.len() {
        10 if digits(isbn.strip_suffix('X').unwrap_or(&isbn)) => {
            let base = format!("978{}", &isbn[..9]);
            if isbn10(&base)? != isbn {
                return None;
            }
            base
        }
        13 if digits(&isbn) && isbn.starts_with("97") && matches!(isbn.as_bytes()[2], b'8' | b'9') => {
            isbn[..12].to_owned()
        }
        _ => return None,
    };
    let sum: u32 = base
        .bytes()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    let full = format!("{base}{}", (10 - sum % 10) % 10);
    (isbn.len() == 10 || isbn == full).then_some(full)
}

fn isbn10(isbn: &str) -> Option<String> {
    let body = &isbn.strip_prefix("978")?[..9];
    let sum: u32 = body
        .bytes()
        .zip((2..=10).rev())
        .map(|(b, weight)| u32::from(b - b'0') * weight)
        .sum();
    let check = (11 - sum % 11) % 11;
    let digit = if check == 10 {
        'X'
    } else {
        char::from(b'0' + check as u8)
    };
    Some(format!("{body}{digit}"))
}
