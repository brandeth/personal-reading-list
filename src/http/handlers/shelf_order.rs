use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Shelf, ShelfPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SwapShelves {
    first_id: u64,
    second_id: u64,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SwapShelves>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let mut shelves = Shelf::lock_for_reader(&user).await?;
        let Some(index) = shelves
            .windows(2)
            .position(|pair| pair[0].id == form.first_id && pair[1].id == form.second_id)
        else {
            invalid!(first_id => "The shelf order has changed. Check the list and try again.");
        };
        user.authorize(ShelfPolicy::manage, &shelves[index]).await?;
        user.authorize(ShelfPolicy::manage, &shelves[index + 1]).await?;
        shelves.swap(index, index + 1);
        for (position, shelf) in shelves.iter_mut().enumerate() {
            if shelf.default_kind.is_none() && shelf.position != position as u32 {
                update!(shelf {
                    position: position as u32
                })
                .await?;
            }
        }
        Ok(Redirect::back())
    })
    .await
}
