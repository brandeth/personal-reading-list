use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> Page {
    inertia::render(
        "Library",
        props! {
            readerName => &user.name,
            books => serde_json::json!([]),
        },
    )
    .encrypt_history(true)
}
