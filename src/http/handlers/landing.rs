use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;

pub async fn show(user: Option<Authenticated<User>>) -> Page {
    inertia::render("Landing", props! { signedIn => user.is_some() })
}
