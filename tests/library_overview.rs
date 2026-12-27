use app::models::{Book, BookMetadata, LibraryEntry, ReadingGoal, Shelf, User};
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::Value;

#[laravel::test]
async fn saved_search_only_matches_the_readers_own_entries(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let metadata = BookMetadata {
        title: "Kindred".into(),
        contributors: Json(vec!["Octavia Butler".into()]),
        isbn13: Some("9780807083697".into()),
        ..Default::default()
    };
    let book = create!(Book { metadata }).await?;
    for reader in [&user, &other] {
        let shelves = Shelf::listing(reader).await?;
        let mut entry = LibraryEntry::add(reader, &book, &shelves[1]).await?;
        if reader.id == user.id {
            update!(entry {
                note: "Revisit".to_owned()
            })
            .await?;
        }
    }
    for term in ["kindred", "BUTLER", "9780807083697", "revisit"] {
        app.get(format!("/library?shelf=all&search={term}"))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("listing.search", term)
            .equals("listing.total", 1)
            .equals("books.0.title", "Kindred");
    }
    app.get("/library?search=revisit")
        .acting_as(&other)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("books", 0);
    Ok(())
}

#[laravel::test]
async fn overview_limits_each_shelf_and_pages_large_libraries(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let shelves = Shelf::listing(&user).await?;
    let club = Shelf::factory().for_(Shelf::user, &user).create().await?;
    let mut ids = Vec::new();
    app.freeze_time();
    for (index, book) in Book::factory().count(120).create().await?.iter().enumerate() {
        let shelf = match index {
            0..=6 => &shelves[0],
            7..=14 => &club,
            _ => &shelves[1],
        };
        ids.push(LibraryEntry::add(&user, book, shelf).await?.id);
    }

    app.get("/library")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("books", 18)
        .equals("shelves.0.count", 7)
        .equals("shelves.1.count", 105)
        .equals("shelves.2.count", 0)
        .equals("shelves.3.count", 8)
        .satisfies("books", |books: Vec<Value>| {
            [&shelves[0], &shelves[1], &club]
                .iter()
                .zip([6, 119, 14])
                .all(|(shelf, last)| {
                    let previews: Vec<_> = books
                        .iter()
                        .filter(|b| b["shelfId"] == shelf.id)
                        .map(|b| b["id"].as_u64().unwrap())
                        .collect();
                    previews == ids[last - 5..=last].iter().rev().copied().collect::<Vec<_>>()
                })
        });

    app.get("/library?shelf=all&page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("listing.total", 120)
        .equals("listing.pages", 5)
        .equals("listing.page", 2)
        .has_count("books", 24)
        .equals("books.0.id", ids[95])
        .equals("books.23.id", ids[72]);

    app.get(format!("/library?shelf={}&page=999", shelves[1].id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("activeShelf", shelves[1].id)
        .equals("listing.total", 105)
        .equals("listing.page", 5)
        .has_count("books", 9)
        .equals("books.8.id", ids[15]);
    Ok(())
}

#[laravel::test]
async fn filters_match_saved_contributors_and_genres_before_paging(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let shelves = Shelf::listing(&user).await?;
    let foreign = Shelf::listing(&other).await?;
    let metadata = BookMetadata {
        title: "A book".into(),
        contributors: Json(vec!["Zoe".into(), "Lee & Kim".into()]),
        genres: Json(vec!["History".into(), "Art".into()]),
        ..Default::default()
    };
    let mut book = create!(Book { metadata }).await?;
    let mut saved = LibraryEntry::add(&user, &book, &shelves[0]).await?;
    update!(saved {
        rating: 4,
        finished_on: date(2020, 1, 2)
    })
    .await?;
    let mut private = LibraryEntry::add(&other, &book, &foreign[1]).await?;
    update!(private { rating: 4 }).await?;
    let changed = BookMetadata {
        title: "Z book".into(),
        contributors: Json(vec!["Ada".into()]),
        genres: Json(vec!["Crime".into()]),
        ..Default::default()
    };
    update!(book {
        metadata: changed.clone()
    })
    .await?;
    for _ in 0..25 {
        let newer = create!(Book {
            metadata: changed.clone()
        })
        .await?;
        LibraryEntry::add(&user, &newer, &shelves[1]).await?;
    }
    for filters in [
        "sort=title",
        "sort=date_read",
        "sort=rating",
        "author=LEE%20%26%20kim",
        "genre=art",
        "rating=4",
    ] {
        app.get(format!("/library?shelf=all&{filters}"))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("books.0.id", saved.id);
    }
    for sort in ["author", "genre"] {
        app.get(format!("/library?shelf=all&sort={sort}&page=2"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .has_count("books", 2)
            .equals("books.1.id", saved.id);
    }
    app.get("/library?shelf=all&genre=ART&author=lee&rating=4&page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("listing.total", 1)
        .equals("listing.page", 1)
        .equals("books.0.id", saved.id);
    for filters in ["author=%25", "genre=art&rating=5", "author=lee&genre=crime"] {
        app.get(format!("/library?shelf=all&{filters}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("listing.total", 0)
            .has_count("books", 0);
    }
    app.get(format!("/library?shelf={}&author=lee", shelves[1].id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("books", 0);
    app.get("/library?shelf=all&sort=invalid&page=0&rating=7")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("listing.sort", "recent")
        .equals("listing.page", 1)
        .equals("listing.total", 26);
    Ok(())
}

#[laravel::test]
async fn yearly_goal_and_completions_are_private_and_independent_of_shelf(app: Application) -> laravel::Result<()> {
    app.put("/reading-goal").await.assert_redirect_to("/login");
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let shelves = Shelf::listing(&user).await?;
    let year = laravel::now().year();
    let dates = [
        date(year - 1, 12, 31),
        date(year, 1, 1),
        date(year, 12, 31),
        date(year + 1, 1, 1),
    ];
    for (i, day) in dates.into_iter().enumerate() {
        let book = Book::factory().create().await?;
        let mut entry = LibraryEntry::add(&user, &book, &shelves[i % 3]).await?;
        update!(entry { finished_on: day }).await?;
    }
    for target in ["0", "-1", "1.5", ""] {
        app.put("/reading-goal")
            .acting_as(&user)
            .form([("target", target)])
            .await
            .assert_invalid(&["target"]);
    }
    for target in [10, 1] {
        app.put("/reading-goal")
            .acting_as(&user)
            .form([
                ("target", target.to_string()),
                ("user_id", other.id.to_string()),
                ("year", "1999".into()),
            ])
            .await
            .assert_redirect_to("/library");
        app.get("/library")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("overview.finished", 2)
            .equals("overview.year", year)
            .equals("overview.target", target);
    }
    assert_eq!(ReadingGoal::query().count().await?, 1);
    app.get("/library")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("books", 0)
        .equals("overview.finished", 0)
        .equals("overview.target", Value::Null);
    app.travel_to(date(year + 1, 1, 1).at(0, 0, 0, 0).in_tz("UTC").unwrap());
    app.get("/library")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("overview.year", year + 1)
        .equals("overview.target", Value::Null);
    Ok(())
}
