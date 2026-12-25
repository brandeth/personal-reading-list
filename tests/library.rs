use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn guests_can_browse_the_sample_library(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Library")
        .equals("signedIn", false)
        .missing("readerName")
        .has_count("books", 45)
        .equals("goal.year", 2026)
        .equals("goal.target", 24)
        .satisfies("books", |books: Vec<Value>| {
            books
                .iter()
                .filter(|book| book["finished"].as_str().is_some_and(|date| date.starts_with("2026-")))
                .count()
                == 15
        });
}

#[laravel::test]
async fn guests_must_register_before_accessing_private_routes(app: Application) {
    app.get("/library").await.assert_redirect_to("/register");
    app.post("/logout").await.assert_redirect_to("/register");
}
