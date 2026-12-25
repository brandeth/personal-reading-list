use laravel::inertia::{self, Page, props};

pub async fn index() -> Page {
    let books: serde_json::Value = serde_json::from_str(include_str!("../../../database/seeders/guest-books.json"))
        .expect("invalid guest library fixture");

    inertia::render(
        "Library",
        props! {
            books,
            goal => serde_json::json!({ "year": 2026, "target": 24 }),
        },
    )
}
