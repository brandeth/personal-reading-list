use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::library;
use crate::models::{Shelf, User};

pub async fn create() -> Page {
    inertia::render("auth/Register", props! {})
}

#[laravel::input(fills = User)]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let registration = db::transaction(async |_| {
        let user = create!(User { ..form }).await?;
        Shelf::lock_for_reader(&user).await?;
        Ok(user)
    })
    .await;
    let user = match registration {
        Ok(user) => user,
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(email => "This email address is already registered.");
        }
        Err(error) => return Err(error),
    };

    auth.login(&user).await?;

    Ok(redirect!(library::index))
}
