use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;

pub async fn index(user: Option<Authenticated<User>>) -> Page {
    let books: serde_json::Value = serde_json::from_str(include_str!("../../../database/seeders/guest-books.json"))
        .expect("invalid guest library fixture");

    inertia::render(
        "Library",
        props! {
            books,
            signedIn => user.is_some(),
            goal => serde_json::json!({ "year": 2026, "target": 24 }),
        },
    )
}
