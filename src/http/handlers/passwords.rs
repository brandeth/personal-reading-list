use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

#[laravel::query]
pub struct ResetLink {
    #[default]
    #[transform(lowercase)]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn edit(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    if passwords.validate(&email, &token).await?.is_none() {
        return Ok(inertia::render("auth/ResetPassword", props! {}));
    }

    Ok(inertia::render("auth/ResetPassword", props! { email, token }).encrypt_history(true))
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn update(
    passwords: Passwords<User>,
    inertia: Inertia,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;
    inertia.clear_history();

    Ok(redirect!(sessions::create).with(
        "status",
        "Your password has been reset. Sign in with your new password.",
    ))
}
