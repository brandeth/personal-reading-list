use laravel::prelude::*;

use crate::http::handlers::library;

pub fn routes(route: &mut Router) {
    route.get("/", library::index);

    route.fallback(async || laravel::abort(404));
}
