use app::models::{Book, Shelf, User};
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::Value;

const SEARCH: &str = "https://openlibrary.org/search.json*";

fn selection(book: &Value, shelf_id: u64) -> Value {
    json!({"page_key": book["pageKey"], "result_id": book["resultId"], "shelf_id": shelf_id})
}

#[laravel::test]
async fn readers_keep_their_selected_edition_and_cannot_save_the_same_work_twice(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let shelves = Shelf::listing(&user).await?;
    let club = Shelf::factory().for_(Shelf::user, &other).create().await?;
    let http = client::fake().with(
        SEARCH,
        client::sequence()
            .push(json!({"numFound":2,"docs":[
                {"title":"First", "key":"/works/OL1W", "editions":{"docs":[
                    {"key":"/books/OL2M","isbn":["0-8044-2957-x"],"publisher":["Press"],"publish_date":["1999"]}
                ]}},
                {"title":"Reprint","key":"OL1W","edition_key":["OL3M"]}
            ]}))
            .push(json!({"numFound":1,"docs":[{"title":"Reprint","key":"OL1W","edition_key":["OL3M"]}]}))
            .push(json!({"numFound":3,"docs":[
                {"title":"Original","edition_key":["OL2M"]},
                {"title":"Reprint","edition_key":["invalid","OL4M","OL3M"]},
                {"title":"Original","isbn":["9780743273565","080442957X"]}
            ]})),
    );
    let first = app.get("/api/catalog?q=first").acting_as(&user).await;
    first
        .assert_ok()
        .assert_json_count_at("books", 1)
        .assert_json_path("books.0.saved", false);
    let book = &first.json()["books"][0];
    app.post("/entries")
        .form(selection(book, shelves[1].id))
        .await
        .assert_redirect_to("/login");
    app.post("/entries")
        .acting_as(&user)
        .form(selection(book, club.id))
        .await
        .assert_invalid(&["shelf_id"]);
    app.assert_database_count("books", 0).await;
    app.post("/entries")
        .from("/library")
        .acting_as(&user)
        .form(selection(book, shelves[1].id))
        .await
        .assert_redirect_back();
    app.get("/library?shelf=all")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("shelves.1.count", 1)
        .equals("books.0.title", "First")
        .equals("books.0.isbn10", "080442957X")
        .equals("books.0.isbn13", "9780804429573")
        .equals("books.0.publisher", "Press")
        .equals("books.0.publishedDate", "1999");
    app.travel(2.seconds());
    let second = app.get("/api/catalog?q=reprint").acting_as(&user).await;
    second.assert_ok().assert_json_path("books.0.saved", true);
    let edition = &second.json()["books"][0];
    app.post("/entries")
        .acting_as(&user)
        .form(selection(edition, shelves[2].id))
        .await
        .assert_invalid(&["duplicate"]);
    app.get("/api/catalog?q=reprint")
        .acting_as(&other)
        .await
        .assert_json_path("books.0.saved", false);
    app.post("/entries")
        .from("/library")
        .acting_as(&other)
        .form(selection(edition, club.id))
        .await
        .assert_redirect_back();
    app.get("/library")
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("books.0.title", "Reprint")
        .equals("books.0.editionId", "OL3M")
        .equals("books.0.shelfId", club.id);
    assert_eq!(user.library_entries().first_or_fail().await?.shelf_id, shelves[1].id);
    assert_eq!(
        Book::query().first_or_fail().await?.metadata.source_work_id.as_deref(),
        Some("OL1W")
    );
    app.travel(2.seconds());
    let incomplete = app.get("/api/catalog?q=editions").acting_as(&other).await;
    incomplete
        .assert_ok()
        .assert_json_path("books.0.saved", true)
        .assert_json_path("books.1.saved", true)
        .assert_json_path("books.2.saved", true);
    app.post("/entries")
        .acting_as(&other)
        .form(selection(&incomplete.json()["books"][0], club.id))
        .await
        .assert_invalid(&["duplicate"]);
    app.assert_database_count("books", 1).await;
    app.assert_database_count("library_entries", 2).await;
    http.assert_sent_count(3);
    Ok(())
}

#[laravel::test]
async fn guest_additions_and_saved_flags_are_scoped_to_the_demo_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = client::fake().with(
        SEARCH,
        json!({"numFound":3,"docs":[
            {"title":"Gatsby","key":"OL5W","isbn":["incorrect","0-7432-7356-7"]},
            {"title":"New","key":"OL6W"},
            {"title":"New","edition_key":["OL7M"]}
        ]}),
    );
    let search = "/api/catalog?q=books&guest=true";
    let first = app.get(search).acting_as(&user).await;
    first.assert_ok().assert_json_path("books.0.saved", true);
    let books = &first.json()["books"];
    let added = app
        .post("/guest/entries")
        .with_cookies_from(&first)
        .from("/guest")
        .form(selection(&books[1], 4))
        .await;
    added.assert_redirect_back();
    let refresh = app.get("/guest").with_cookies_from(&added).await;
    refresh
        .assert_inertia()
        .equals("shelves.3.count", 6)
        .has_count("books", 46)
        .equals("books.45.title", "New")
        .equals("books.45.shelf", "Favorites");
    app.get(search)
        .with_cookies_from(&refresh)
        .await
        .assert_json_path("books.1.saved", true)
        .assert_json_path("books.2.saved", false);
    app.post("/guest/entries")
        .with_cookies_from(&refresh)
        .form(selection(&books[1], 2))
        .await
        .assert_invalid(&["duplicate"]);
    app.get(search).await.assert_json_path("books.1.saved", false);
    app.get("/api/catalog?q=books")
        .acting_as(&user)
        .await
        .assert_json_path("books.1.saved", false);
    app.assert_database_count("books", 0).await;
    http.assert_sent_count(1);
    Ok(())
}

#[laravel::test]
async fn missing_work_ids_use_editions_or_valid_isbns_but_never_titles(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let shelf = Shelf::listing(&user).await?[1].id;
    let http = client::fake().with(
        SEARCH,
        json!({"numFound":5,"docs":[
            {"title":"Same","isbn":["978-0-7432-7356-5"]},
            {"title":"Same","isbn":["0743273567"]},
            {"title":"Same","edition_key":["OL12M"]},
            {"title":"Same","key":"OL13W"},
            {"title":"Same","key":"OLbadW","isbn":["9780743273564"],"edition_key":["bad"]}
        ]}),
    );
    let first = app.get("/api/catalog?q=same").acting_as(&user).await;
    first.assert_ok().assert_json_path("books.4.resultId", Value::Null);
    let books = &first.json()["books"];
    for i in [0, 2, 3] {
        app.post("/entries")
            .from("/library")
            .acting_as(&user)
            .form(selection(&books[i], shelf))
            .await
            .assert_redirect_back();
    }
    for i in [1, 2] {
        app.post("/entries")
            .acting_as(&user)
            .form(selection(&books[i], shelf))
            .await
            .assert_invalid(&["duplicate"]);
    }
    app.assert_database_count("library_entries", 3).await;
    app.assert_database_count("books", 3).await;
    http.assert_sent_count(1);
    Ok(())
}

#[laravel::test]
async fn expired_or_forged_selections_never_create_books(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let shelf = Shelf::listing(&user).await?[1].id;
    let http = client::fake().with(SEARCH, json!({"numFound":1,"docs":[{"title":"Real","key":"OL1W"}]}));
    let first = app.get("/api/catalog?q=real").await;
    let book = &first.json()["books"][0];
    let mut forged = selection(book, shelf);
    forged["result_id"] = json!("fabricated");
    app.post("/entries")
        .acting_as(&user)
        .form(forged)
        .await
        .assert_invalid(&["result_id"]);
    app.post("/guest/entries")
        .form(selection(book, 999))
        .await
        .assert_invalid(&["shelf_id"]);
    app.travel(16.minutes());
    app.post("/entries")
        .acting_as(&user)
        .form(selection(book, shelf))
        .await
        .assert_invalid(&["result_id"]);
    app.post("/guest/entries")
        .form(selection(book, 2))
        .await
        .assert_invalid(&["result_id"]);
    app.assert_database_count("books", 0).await;
    http.assert_sent_count(1);
    Ok(())
}
