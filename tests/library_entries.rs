use app::models::{Book, BookMetadata, DefaultShelf, LibraryEntry, Shelf, User};
use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn readers_keep_their_saved_edition_and_private_reading_data(_app: Application) -> laravel::Result<()> {
    let first = User::factory().create().await?;
    let second = User::factory().create().await?;
    let read = create!(Shelf {
        user: &first,
        name: "Read",
        default_kind: DefaultShelf::Read,
        position: 2,
    })
    .await?;
    let favorites = Shelf::factory().for_(Shelf::user, &second).create().await?;
    let original = BookMetadata {
        source_work_id: Some("OL123W".into()),
        source_edition_id: Some("OL123M".into()),
        title: "The Example".into(),
        contributors: Json(vec!["Ada Author".into(), "Bea Writer".into()]),
        isbn10: Some("0743273567".into()),
        isbn13: Some("9780743273565".into()),
        cover_url: Some("https://example.test/cover.jpg".into()),
        publisher: Some("Example Press".into()),
        description: Some("First edition".into()),
        page_count: Some(180),
        genres: Json(vec!["Fiction".into(), "Classics".into()]),
        published_date: Some("1925".into()),
    };
    let mut book = create!(Book {
        metadata: original.clone()
    })
    .await?;
    let mut saved = LibraryEntry::add(&first, &book, &read).await?;
    update!(saved {
        rating: 5,
        note: "Read again",
        finished_on: date(2026, 6, 1),
    })
    .await?;

    let revised = BookMetadata {
        source_edition_id: Some("OL456M".into()),
        title: "The Example, revised".into(),
        page_count: Some(212),
        isbn10: None,
        isbn13: None,
        ..original.clone()
    };
    update!(book {
        metadata: revised.clone()
    })
    .await?;
    LibraryEntry::add(&second, &book, &favorites).await?;

    let first_copy = first.library_entries().first_or_fail().await?;
    assert_eq!(*first_copy.metadata_snapshot, original);
    assert_eq!(first_copy.rating, Some(5));
    assert_eq!(first_copy.note.as_deref(), Some("Read again"));
    assert_eq!(first_copy.finished_on, Some(date(2026, 6, 1)));
    let second_copy = second.library_entries().first_or_fail().await?;
    assert_eq!(*second_copy.metadata_snapshot, revised);
    assert_eq!(second_copy.rating, None);
    assert_eq!(second_copy.note, None);
    assert_eq!(second_copy.finished_on, None);
    assert_eq!(book.library_entries().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn another_edition_cannot_duplicate_a_known_work(_app: Application) -> laravel::Result<()> {
    let metadata = BookMetadata {
        source_work_id: Some("OL123W".into()),
        source_edition_id: Some("OL123M".into()),
        title: "First edition".into(),
        ..Default::default()
    };
    create!(Book {
        metadata: metadata.clone()
    })
    .await?;
    let other_edition = BookMetadata {
        source_edition_id: Some("OL456M".into()),
        title: "Revised edition".into(),
        ..metadata
    };
    let error = create!(Book {
        metadata: other_edition
    })
    .await
    .unwrap_err();
    assert!(db::is_unique_violation(&error));
    Ok(())
}

#[laravel::test]
async fn a_known_edition_is_unique_even_without_a_work_id_or_isbn(_app: Application) -> laravel::Result<()> {
    let metadata = BookMetadata {
        source_edition_id: Some("OL123M".into()),
        title: "Collected Poems".into(),
        ..Default::default()
    };
    create!(Book {
        metadata: metadata.clone()
    })
    .await?;
    let error = create!(Book { metadata }).await.unwrap_err();
    assert!(db::is_unique_violation(&error));
    Ok(())
}

#[laravel::test]
async fn readers_can_save_distinct_unidentified_books_but_only_once_each(_app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let first = Shelf::factory().for_(Shelf::user, &reader).create().await?;
    let second = Shelf::factory().for_(Shelf::user, &reader).create().await?;
    let metadata = BookMetadata {
        title: "Collected Poems".into(),
        ..Default::default()
    };
    let book = create!(Book {
        metadata: metadata.clone()
    })
    .await?;
    let namesake = create!(Book { metadata }).await?;
    LibraryEntry::add(&reader, &book, &first).await?;
    LibraryEntry::add(&reader, &namesake, &second).await?;
    assert_eq!(reader.library_entries().count().await?, 2);

    let error = LibraryEntry::add(&reader, &book, &second).await.unwrap_err();
    assert!(db::is_unique_violation(&error));
    Ok(())
}

#[laravel::test]
async fn a_reader_cannot_add_or_move_books_to_another_readers_shelf(_app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let own = Shelf::factory().for_(Shelf::user, &reader).create().await?;
    let other = Shelf::factory().create().await?;
    let book = Book::factory().create().await?;

    let error = db::transaction(async |_| LibraryEntry::add(&reader, &book, &other).await)
        .await
        .unwrap_err();
    assert!(db::is_foreign_key_violation(&error));

    let mut entry = LibraryEntry::add(&reader, &book, &own).await?;
    let error = db::transaction(async |_| update!(entry { shelf_id: other.id }).await)
        .await
        .unwrap_err();
    assert!(db::is_foreign_key_violation(&error));
    assert_eq!(own.library_entries().first_or_fail().await?.id, entry.id);
    assert_eq!(other.library_entries().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn unknown_page_counts_and_ratings_stay_null_instead_of_using_invalid_values(
    _app: Application,
) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let shelf = Shelf::factory().for_(Shelf::user, &reader).create().await?;
    let book = Book::factory().create().await?;
    let mut entry = LibraryEntry::add(&reader, &book, &shelf).await?;
    assert_eq!(entry.metadata_snapshot.page_count, None);
    assert_eq!(entry.rating, None);

    for rating in [0_u8, 6] {
        let error = db::transaction(async |_| update!(entry { rating }).await)
            .await
            .unwrap_err();
        assert!(db::is_check_violation(&error));
    }
    let metadata = BookMetadata {
        page_count: Some(0),
        ..book.metadata
    };
    let error = create!(Book { metadata }).await.unwrap_err();
    assert!(db::is_check_violation(&error));
    Ok(())
}

#[laravel::test]
async fn an_occupied_shelf_cannot_be_deleted_but_removing_its_owner_cleans_up(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let shelf = Shelf::factory().for_(Shelf::user, &reader).create().await?;
    let book = Book::factory().create().await?;
    let entry = LibraryEntry::add(&reader, &book, &shelf).await?;
    let error = db::transaction(async |_| shelf.clone().delete().await)
        .await
        .unwrap_err();
    assert!(db::is_foreign_key_violation(&error));
    app.assert_model_exists(&entry).await;

    reader.delete().await?;
    app.assert_model_missing(&entry).await;
    app.assert_model_missing(&shelf).await;
    app.assert_model_exists(&book).await;
    Ok(())
}

#[laravel::test]
async fn a_default_shelf_kind_is_unique_per_reader(_app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let another = User::factory().create().await?;
    for user in [&reader, &another] {
        create!(Shelf {
            user,
            name: "Want to Read",
            default_kind: DefaultShelf::WantToRead,
            position: 0,
        })
        .await?;
    }
    let shelf = reader.shelves().first_or_fail().await?;
    assert_eq!(shelf.default_kind, Some(DefaultShelf::WantToRead));
    let error = create!(Shelf {
        user: &reader,
        name: "Duplicate",
        default_kind: DefaultShelf::WantToRead,
        position: 1,
    })
    .await
    .unwrap_err();
    assert!(db::is_unique_violation(&error));
    Ok(())
}
