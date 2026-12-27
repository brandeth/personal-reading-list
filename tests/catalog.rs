use laravel::http::client;
use laravel::testing::prelude::*;

const SEARCH: &str = "https://openlibrary.org/search.json*";

#[laravel::test]
async fn catalog_pages_are_cached_and_share_a_request_limit(app: Application) {
    let books: Vec<_> = (1..=24).map(|i| json!({"title": format!("Book {i}")})).collect();
    let http = client::fake().with(
        SEARCH,
        client::sequence()
            .push(json!({"numFound": 25, "docs": books}))
            .push(json!({"num_found": 25, "docs": [{"title": "Last"}]}))
            .push(json!({"numFound": 0, "docs": []})),
    );
    app.freeze_time();
    app.get("/api/catalog?q=Ursula%20K.%20Le%20Guin")
        .await
        .assert_ok()
        .assert_json_count_at("books", 24)
        .assert_json(json!({"hasMore": true, "total": 25, "books": [{"title":"Book 1"}]}));
    http.assert_sent(|r| {
        r.url().contains("q=Ursula+K.+Le+Guin")
            && r.url().contains("limit=24")
            && r.url().contains("page=1")
            && r.url().contains("number_of_pages_median")
            && r.header("user-agent").is_some_and(|ua| ua.starts_with("Bookshelf/"))
    });
    let first = "/api/catalog?q=ursula++k.+le+guin";
    app.get(first).await.assert_ok().assert_json_count_at("books", 24);
    app.get("/api/catalog?q=other")
        .await
        .assert_status(429)
        .assert_header("retry-after", "1");
    http.assert_sent_count(1);

    app.travel(1.second());
    app.get(format!("{first}&page=2"))
        .await
        .assert_ok()
        .assert_json(json!({"hasMore": false, "total": 25, "books": [{"title":"Last"}]}));
    http.assert_sent(|r| r.url().contains("page=2"));
    app.travel(16.minutes());
    app.get(first).await.assert_ok().assert_json_count_at("books", 0);
    app.get(first).await.assert_ok().assert_json_count_at("books", 0);
    http.assert_sent_count(3);
}

#[laravel::test]
async fn catalog_maps_work_metadata_and_tolerates_incomplete_records(app: Application) {
    let http = client::fake().with(SEARCH, json!({
        "numFound": 4, "num_found": 4,
        "docs": [
            {"key": "/works/OL123W", "title": "Good Omens", "author_name": ["Neil Gaiman", " ", "Terry Pratchett"],
             "first_publish_year": 1990, "number_of_pages_median": 288, "cover_i": 42},
            {"title": "Another", "key": "untrusted", "author_name": null, "cover_i": -1, "number_of_pages_median": "unknown"},
            null, {"title": " "}
        ]
    }));
    app.get("/api/catalog?q=Good+Omens").await.assert_ok().assert_json_count_at("books", 2)
        .assert_json(json!({"books": [
            {"workId": "OL123W", "title": "Good Omens", "authors": ["Neil Gaiman", "Terry Pratchett"],
             "firstPublishYear": 1990, "pageCount": 288, "coverUrl": "https://covers.openlibrary.org/b/id/42-M.jpg"},
            {"title": "Another", "authors": [], "coverUrl": null, "workId": null, "pageCount": null, "firstPublishYear": null}
        ]}));
    http.assert_sent_count(1);
}

#[laravel::test]
async fn catalog_accepts_formatted_isbns_and_rejects_empty_or_oversized_queries(app: Application) {
    let http = client::fake().with(SEARCH, json!({"numFound": 0, "docs": []}));
    app.get("/api/catalog").await.assert_status(400);
    app.get("/api/catalog?q=+++").await.assert_status(400);
    app.get(format!("/api/catalog?q={}", "a".repeat(201)))
        .await
        .assert_status(400);
    http.assert_nothing_sent();
    app.get("/api/catalog?q=978-0-7432-7356-5").await.assert_ok();
    app.get("/api/catalog?q=9780743273565").await.assert_ok();
    http.assert_sent(|r| r.url().contains("q=isbn%3A9780743273565"));
    app.travel(2.seconds());
    app.get("/api/catalog?q=ISBN+0-8044-2957-x").await.assert_ok();
    http.assert_sent(|r| r.url().contains("q=isbn%3A080442957X"));
    http.assert_sent_count(2);
}

#[laravel::test]
async fn catalog_recovers_from_unavailable_malformed_and_slow_responses(app: Application) {
    let http = client::fake().with(
        SEARCH,
        client::sequence()
            .push(client::failed_connection())
            .push(503)
            .push("invalid json")
            .push(json!({"docs": {}}))
            .push(json!({"numFound": 1, "docs": [null]}))
            .push(504)
            .push(json!({"numFound": 0, "docs": []})),
    );
    for status in [502, 502, 502, 502, 502, 504, 200] {
        app.get("/api/catalog?q=Dune").await.assert_status(status);
        app.travel(2.seconds());
    }
    http.assert_sent_count(7);
}

#[laravel::test]
async fn provider_backoff_blocks_cache_misses_only(app: Application) {
    let empty = json!({"numFound": 0, "docs": []});
    let http = client::fake().with(
        SEARCH,
        client::sequence()
            .push(empty.clone())
            .push(client::response().status(429).header("retry-after", "12"))
            .push(empty),
    );
    app.freeze_time();
    app.get("/api/catalog?q=cached").await.assert_ok();
    app.travel(2.seconds());
    app.get("/api/catalog?q=first")
        .await
        .assert_status(429)
        .assert_header("retry-after", "12");
    app.travel(5.seconds());
    app.get("/api/catalog?q=cached").await.assert_ok();
    app.get("/api/catalog?q=second")
        .await
        .assert_status(429)
        .assert_header("retry-after", "7");
    http.assert_sent_count(2);
    app.travel(7.seconds());
    app.get("/api/catalog?q=first").await.assert_ok();
    http.assert_sent_count(3);
}
