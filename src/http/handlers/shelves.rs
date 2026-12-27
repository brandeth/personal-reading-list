use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::library;
use crate::models::{DefaultShelf, Shelf, ShelfPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ShelfName {
    #[validate(required, max_length(80))]
    name: String,
    original_name: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteShelf {
    #[validate(accepted)]
    confirmed: bool,
    #[validate(required)]
    original_name: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ShelfName>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let shelves = Shelf::lock_for_reader(&user).await?;
        validate_name(&shelves, &form.name, None)?;
        let position = shelves.iter().map(|s| s.position).max().unwrap_or_default() + 1;
        create!(Shelf {
            user: &user,
            name: form.name,
            position
        })
        .await?;
        Ok(Redirect::back())
    })
    .await
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<ShelfName>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let shelves = Shelf::lock_for_reader(&user).await?;
        let mut shelf = custom_shelf(&user, &shelves, id).await?;
        if form.original_name.as_deref() != Some(&shelf.name) {
            invalid!(name => "This shelf was renamed. Check its new name and try again.");
        }
        validate_name(&shelves, &form.name, Some(id))?;
        update!(shelf { name: form.name }).await?;
        Ok(Redirect::back())
    })
    .await
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<DeleteShelf>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let shelves = Shelf::lock_for_reader(&user).await?;
        let shelf = custom_shelf(&user, &shelves, id).await?;
        if shelf.name != form.original_name {
            invalid!(confirmed => "This shelf was renamed. Check its new name before deleting it.");
        }
        let destination = shelves
            .iter()
            .find(|s| s.default_kind == Some(DefaultShelf::WantToRead))
            .or_abort(404)?;
        update!(shelf.library_entries() { shelf_id: destination.id }).await?;
        shelf.delete().await?;
        Ok(redirect!(library::index))
    })
    .await
}

async fn custom_shelf(user: &User, shelves: &[Shelf], id: u64) -> laravel::Result<Shelf> {
    let shelf = shelves.iter().find(|s| s.id == id).or_abort(404)?;
    user.authorize(ShelfPolicy::manage, shelf).await?;
    Ok(shelf.clone())
}

fn validate_name(shelves: &[Shelf], name: &str, except: Option<u64>) -> laravel::Result<()> {
    let normalized = name.to_lowercase();
    if normalized == "all books"
        || shelves
            .iter()
            .any(|s| Some(s.id) != except && s.name.to_lowercase() == normalized)
    {
        invalid!(name => "You already have a shelf with this name.");
    }
    Ok(())
}
