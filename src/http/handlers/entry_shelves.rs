use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{LibraryEntry, Shelf, User};

#[laravel::input]
#[validate(authenticated)]
pub struct MoveBook {
    from_shelf_id: u64,
    shelf_id: u64,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<MoveBook>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let shelves = Shelf::lock_for_reader(&user).await?;
        let mut entry = user
            .library_entries()
            .filter(LibraryEntry::id.eq(id))
            .first_or_fail()
            .await?;
        if entry.shelf_id != form.from_shelf_id {
            invalid!(shelf_id => "This book has already moved. Check its shelf and try again.");
        }
        if !shelves.iter().any(|s| s.id == form.shelf_id) {
            invalid!(shelf_id => "That shelf is unavailable. Choose another shelf.");
        }
        update!(entry {
            shelf_id: form.shelf_id
        })
        .await?;
        Ok(Redirect::back())
    })
    .await
}
