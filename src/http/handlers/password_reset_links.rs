use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

pub async fn create() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(redirect!(create).with(
        "status",
        "If this email belongs to an account, a reset link will arrive shortly. Check your spam folder, too.",
    ))
}
