use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{guest_library, library, registration, sessions};

pub fn routes(route: &mut Router) {
    route.get("/", guest_library::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registration::create);
        route
            .post("/register", registration::store)
            .middleware(Throttle::per_minute(10));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/library", library::index);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
