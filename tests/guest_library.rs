use app::models::{Shelf, User};
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn guest_edits_survive_refresh_but_are_isolated_and_expire(app: Application) {
    let first = app.get("/guest").await;
    let second = app.get("/guest").await;
    let created = app
        .post("/guest/shelves")
        .from("/guest")
        .with_cookies_from(&first)
        .form([("name", "  Holiday  ")])
        .await;
    created.assert_redirect_back();
    let moved = app
        .patch("/guest/entries/25/shelf")
        .from("/guest")
        .with_cookies_from(&created)
        .form([("from_shelf_id", 1), ("shelf_id", 5)])
        .await;
    moved.assert_redirect_back();
    let changed = app
        .put("/guest/reading-goal")
        .from("/guest")
        .with_cookies_from(&moved)
        .form([("target", 30)])
        .await;
    changed.assert_redirect_back();
    let refresh = app.get("/guest").with_cookies_from(&changed).await;
    refresh
        .assert_ok()
        .assert_inertia()
        .equals("goal.target", 30)
        .equals("shelves.0.count", 4)
        .equals("shelves.4.name", "Holiday")
        .equals("shelves.4.count", 1)
        .equals("books.24.title", "Project Hail Mary")
        .equals("books.24.shelf", "Holiday")
        .equals("books.24.shelfId", 5)
        .equals("books.24.progress", Value::Null);
    app.get("/guest")
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .equals("goal.target", 24)
        .has_count("shelves", 4)
        .equals("books.24.shelf", "Currently Reading");
    app.travel(121.minutes());
    app.get("/guest")
        .with_cookies_from(&refresh)
        .await
        .assert_inertia()
        .equals("goal.target", 24)
        .has_count("shelves", 4)
        .equals("shelves.0.count", 5)
        .equals("books.24.progress", 65);
    for table in ["users", "books", "shelves", "library_entries", "reading_goals"] {
        app.assert_database_count(table, 0).await;
    }
}

#[laravel::test]
async fn guest_shelf_changes_preserve_assignments_and_reading_data(app: Application) {
    let created = app.post("/guest/shelves").from("/guest").form([("name", "Club")]).await;
    let renamed = app
        .patch("/guest/shelves/4")
        .from("/guest")
        .with_cookies_from(&created)
        .form([("name", "Classics"), ("original_name", "Favorites")])
        .await;
    renamed.assert_redirect_back();
    let ordered = app
        .patch("/guest/shelf-order")
        .from("/guest")
        .with_cookies_from(&renamed)
        .form([("first_id", 4), ("second_id", 5)])
        .await;
    ordered.assert_redirect_back();
    let preview = app.get("/guest").with_cookies_from(&ordered).await;
    preview
        .assert_inertia()
        .equals("shelves.3.name", "Club")
        .equals("shelves.4.name", "Classics")
        .equals("books.0.shelf", "Classics");
    let deleted = app
        .delete("/guest/shelves/4")
        .from("/guest")
        .with_cookies_from(&preview)
        .form([("original_name", "Classics"), ("confirmed", "1")])
        .await;
    deleted.assert_redirect_back();
    app.get("/guest")
        .with_cookies_from(&deleted)
        .await
        .assert_inertia()
        .has_count("books", 45)
        .has_count("shelves", 4)
        .equals("shelves.1.count", 20)
        .equals("books.0.shelf", "Want to Read")
        .equals("books.0.rating", 5)
        .equals("books.0.note", "Great for re-reading");
}

#[laravel::test]
async fn guest_writes_reject_invalid_or_stale_input(app: Application) {
    for name in [" ", "all books", "read", "FAVORITES", &"x".repeat(81)] {
        app.post("/guest/shelves")
            .form([("name", name)])
            .await
            .assert_invalid(&["name"]);
    }
    app.patch("/guest/shelves/1")
        .form([("name", "Club")])
        .await
        .assert_forbidden();
    app.delete("/guest/shelves/2")
        .form([("original_name", "Want to Read"), ("confirmed", "1")])
        .await
        .assert_forbidden();
    app.delete("/guest/shelves/4")
        .form([("original_name", "Favorites")])
        .await
        .assert_invalid(&["confirmed"]);
    app.patch("/guest/shelves/4")
        .form([("original_name", "Old"), ("name", "Club")])
        .await
        .assert_invalid(&["name"]);
    app.patch("/guest/shelf-order")
        .form([("first_id", 3), ("second_id", 4)])
        .await
        .assert_forbidden();
    app.patch("/guest/shelf-order")
        .form([("first_id", 4), ("second_id", 4)])
        .await
        .assert_invalid(&["first_id"]);
    app.patch("/guest/entries/404/shelf")
        .form([("from_shelf_id", 1), ("shelf_id", 2)])
        .await
        .assert_not_found();
    for (from, to) in [(1, 999), (3, 2)] {
        app.patch("/guest/entries/25/shelf")
            .form([("from_shelf_id", from), ("shelf_id", to)])
            .await
            .assert_invalid(&["shelf_id"]);
    }
    app.put("/guest/reading-goal")
        .form([("target", 0)])
        .await
        .assert_invalid(&["target"]);
}

#[laravel::test]
async fn registration_starts_empty_and_signed_in_demo_changes_stay_separate(app: Application) -> laravel::Result<()> {
    let created = app
        .post("/guest/shelves")
        .from("/guest")
        .form([("name", "Guest club")])
        .await;
    let moved = app
        .patch("/guest/entries/25/shelf")
        .from("/guest")
        .with_cookies_from(&created)
        .form([("from_shelf_id", 1), ("shelf_id", 5)])
        .await;
    let changed = app
        .put("/guest/reading-goal")
        .from("/guest")
        .with_cookies_from(&moved)
        .form([("target", 55)])
        .await;
    let registration = app
        .post("/register")
        .with_cookies_from(&changed)
        .form([
            ("name", "River"),
            ("email", "river@example.test"),
            ("password", "demo-reader-34"),
            ("password_confirmation", "demo-reader-34"),
        ])
        .await;
    registration.assert_redirect_to("/library");
    let private = app.get("/library").with_cookies_from(&registration).await;
    private
        .assert_inertia()
        .has_count("books", 0)
        .has_count("shelves", 3)
        .equals("overview.target", Value::Null);
    let reader = User::query().first_or_fail().await?;
    let account_shelf = Shelf::factory().for_(Shelf::user, &reader).create().await?;
    let demo = app
        .post("/guest/shelves")
        .from("/guest")
        .with_cookies_from(&private)
        .form([("name", "More demo books")])
        .await;
    demo.assert_redirect_back();
    let goal = app
        .put("/guest/reading-goal")
        .from("/guest")
        .with_cookies_from(&demo)
        .form([("target", 88)])
        .await;
    app.get("/guest")
        .with_cookies_from(&goal)
        .await
        .assert_inertia()
        .equals("signedIn", true)
        .equals("goal.target", 88)
        .has_count("books", 45);
    app.get("/library")
        .with_cookies_from(&goal)
        .await
        .assert_inertia()
        .has_count("books", 0)
        .has_count("shelves", 4)
        .equals("shelves.3.id", account_shelf.id)
        .equals("overview.target", Value::Null);
    Ok(())
}
