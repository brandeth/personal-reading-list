use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    entry_shelves, guest_library, landing, library, password_reset_links, passwords, reading_goals, registration,
    sessions, shelf_order, shelves,
};

pub fn routes(route: &mut Router) {
    route.get("/", landing::show);
    route.get("/guest", guest_library::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/register", registration::create);
        route
            .post("/register", registration::store)
            .middleware(Throttle::per_minute(10));

        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(5));
        route.get("/reset-password/{token}", passwords::edit);
        route
            .post("/reset-password", passwords::update)
            .middleware(Throttle::per_minute(10));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/library", library::index);
        route.put("/reading-goal", reading_goals::update);
        route.post("/shelves", shelves::store);
        route.patch("/shelves/{id}", shelves::update);
        route.delete("/shelves/{id}", shelves::destroy);
        route.patch("/shelf-order", shelf_order::update);
        route.patch("/entries/{id}/shelf", entry_shelves::update);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
