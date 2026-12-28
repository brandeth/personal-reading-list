use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    catalog, entries, entry_shelves, guest_library, landing, library, password_reset_links, passwords, reading_goals,
    registration, sessions, shelf_order, shelves,
};

pub fn routes(route: &mut Router) {
    route.get("/", landing::show);
    route.get("/api/catalog", catalog::index);
    route.get("/guest", guest_library::index);
    route.post("/guest/shelves", guest_library::shelves::store);
    route.patch("/guest/shelves/{id}", guest_library::shelves::update);
    route.delete("/guest/shelves/{id}", guest_library::shelves::destroy);
    route.patch("/guest/shelf-order", guest_library::shelf_order::update);
    route.post("/guest/entries", guest_library::entries::store);
    route.patch("/guest/entries/{id}/shelf", guest_library::entry_shelves::update);
    route.put("/guest/reading-goal", guest_library::reading_goals::update);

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
        route.post("/entries", entries::store);
        route.patch("/entries/{id}/shelf", entry_shelves::update);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
