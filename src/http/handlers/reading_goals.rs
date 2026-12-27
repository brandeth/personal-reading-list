use laravel::model::row;
use laravel::prelude::*;

use crate::http::handlers::library;
use crate::models::{ReadingGoal, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SetGoal {
    #[validate(required, min_value(1))]
    target: i32,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SetGoal>,
) -> laravel::Result<Redirect> {
    let goal = row!(ReadingGoal {
        user_id: user.id,
        year: laravel::now().year(),
        target: form.target,
    });
    ReadingGoal::upsert([goal], (ReadingGoal::user_id, ReadingGoal::year), [ReadingGoal::target]).await?;
    Ok(redirect!(library::index))
}
