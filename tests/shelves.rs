use app::models::{Book, DefaultShelf, LibraryEntry, Shelf, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn custom(user: &User, name: &str, position: u32) -> laravel::Result<Shelf> {
    create!(Shelf { user, name, position }).await
}

#[laravel::test]
async fn existing_readers_keep_their_shelves_and_get_only_missing_defaults(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let read = create!(Shelf {
        user: &user,
        name: "Read",
        default_kind: DefaultShelf::Read,
        position: 2
    })
    .await?;
    let club = custom(&user, "Book club", 0).await?;
    for _ in 0..2 {
        app.get("/library")
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("books", 0)
            .has_count("shelves", 4)
            .equals("shelves.0.kind", "currently_reading")
            .equals("shelves.1.kind", "want_to_read")
            .equals("shelves.2.id", read.id)
            .equals("shelves.3.id", club.id)
            .equals("shelves.3.count", 0);
    }
    Ok(())
}

#[laravel::test]
async fn shelf_names_are_trimmed_unique_per_reader_and_cannot_shadow_the_library(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    custom(&other, "Poetry", 3).await?;
    app.post("/shelves")
        .acting_as(&user)
        .from("/library")
        .form([("name", "  Poetry  "), ("default_kind", "read")])
        .await
        .assert_redirect_back();
    let poetry = user.shelves().filter(Shelf::name.eq("Poetry")).first_or_fail().await?;
    assert!(poetry.default_kind.is_none());
    for name in ["  ", "pOetrY", "READ", "all books", &"x".repeat(81)] {
        app.post("/shelves")
            .acting_as(&user)
            .form([("name", name)])
            .await
            .assert_invalid(&["name"]);
    }
    let path = format!("/shelves/{}", poetry.id);
    for name in ["", "Want to Read"] {
        app.patch(&path)
            .acting_as(&user)
            .form([("name", name), ("original_name", "Poetry")])
            .await
            .assert_invalid(&["name"]);
    }
    app.patch(&path)
        .acting_as(&user)
        .from("/library")
        .form([("name", "Verse"), ("original_name", "Poetry")])
        .await
        .assert_redirect_back();
    app.patch(&path)
        .acting_as(&user)
        .form([("name", "Stories"), ("original_name", "Poetry")])
        .await
        .assert_invalid(&["name"]);
    app.delete(&path)
        .acting_as(&user)
        .form([("confirmed", "1"), ("original_name", "Poetry")])
        .await
        .assert_invalid(&["confirmed"]);
    assert_eq!(Shelf::find_or_fail(poetry.id).await?.name, "Verse");
    assert_eq!(user.shelves().count().await?, 4);
    Ok(())
}

#[laravel::test]
async fn protected_and_foreign_shelves_cannot_be_managed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let defaults = Shelf::listing(&user).await?;
    let foreign = Shelf::factory().create().await?;
    for shelf in defaults.iter().chain([&foreign]) {
        let path = format!("/shelves/{}", shelf.id);
        let status = if shelf.user_id == user.id { 403 } else { 404 };
        app.patch(&path)
            .acting_as(&user)
            .form([("name", "Other"), ("original_name", &shelf.name)])
            .await
            .assert_status(status);
        app.delete(&path)
            .acting_as(&user)
            .form([("confirmed", "1"), ("original_name", &shelf.name)])
            .await
            .assert_status(status);
        assert_eq!(Shelf::find_or_fail(shelf.id).await?.name, shelf.name);
    }
    app.patch("/shelf-order")
        .acting_as(&user)
        .form([("first_id", defaults[0].id), ("second_id", defaults[1].id)])
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn reordering_only_swaps_current_neighbors_in_the_readers_custom_shelves(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = custom(&user, "First", 3).await?;
    let second = custom(&user, "Second", 4).await?;
    let third = custom(&user, "Third", 5).await?;
    let other = Shelf::factory().create().await?;
    let swap = |a, b| [("first_id", a), ("second_id", b)];
    app.patch("/shelf-order")
        .from("/library")
        .acting_as(&user)
        .form(swap(first.id, second.id))
        .await
        .assert_redirect_back();
    for target in [
        swap(first.id, second.id),
        swap(second.id, third.id),
        swap(second.id, other.id),
    ] {
        app.patch("/shelf-order")
            .acting_as(&user)
            .form(target)
            .await
            .assert_invalid(&["first_id"]);
    }
    app.get("/library")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("shelves", 6)
        .equals("shelves.3.id", second.id)
        .equals("shelves.4.id", first.id)
        .equals("shelves.5.id", third.id);
    Ok(())
}

#[laravel::test]
async fn moves_refresh_counts_and_do_not_override_a_newer_move(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let shelves = Shelf::listing(&user).await?;
    let club = custom(&user, "Book club", 3).await?;
    let book = Book::factory().create().await?;
    let entry = LibraryEntry::add(&user, &book, &shelves[0]).await?;
    let path = format!("/entries/{}/shelf", entry.id);
    let target = |id| [("from_shelf_id", shelves[0].id), ("shelf_id", id)];
    app.patch(&path)
        .from("/library")
        .acting_as(&user)
        .form(target(club.id))
        .await
        .assert_redirect_back();
    app.patch(&path)
        .acting_as(&user)
        .form(target(shelves[2].id))
        .await
        .assert_invalid(&["shelf_id"]);
    app.get(format!("/library?shelf={}", shelves[0].id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("books", 0)
        .equals("shelves.0.count", 0)
        .equals("shelves.3.count", 1);
    app.get(format!("/library?shelf={}", club.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("activeShelf", club.id)
        .has_count("books", 1)
        .equals("books.0.id", entry.id)
        .equals("books.0.shelfId", club.id)
        .equals("books.0.title", &book.metadata.title);
    Ok(())
}

#[laravel::test]
async fn books_and_move_destinations_are_private(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    let shelf = custom(&reader, "Club", 3).await?;
    let foreign = custom(&other, "Private", 3).await?;
    let book = Book::factory().create().await?;
    let entry = LibraryEntry::add(&reader, &book, &shelf).await?;
    let path = format!("/entries/{}/shelf", entry.id);
    let form = [("from_shelf_id", shelf.id), ("shelf_id", foreign.id)];
    app.patch(&path).acting_as(&other).form(form).await.assert_not_found();
    app.patch(&path)
        .acting_as(&reader)
        .form(form)
        .await
        .assert_invalid(&["shelf_id"]);
    app.get(format!("/library?shelf={}", shelf.id))
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("books", 0)
        .has_count("shelves", 4)
        .equals("shelves.3.count", 0);
    assert_eq!(shelf.library_entries().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn confirmed_deletion_preserves_entries_and_rejects_moves_to_a_deleted_shelf(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let club = custom(&user, "Club", 3).await?;
    let mut entries = Vec::new();
    for book in Book::factory().count(2).create().await? {
        let mut entry = LibraryEntry::add(&user, &book, &club).await?;
        update!(entry {
            note: "Keep this note",
            rating: 4
        })
        .await?;
        entries.push(entry);
    }
    let path = format!("/shelves/{}", club.id);
    app.delete(&path)
        .acting_as(&user)
        .form([("original_name", "Club")])
        .await
        .assert_invalid(&["confirmed"]);
    assert_eq!(club.library_entries().count().await?, 2);
    app.delete(&path)
        .acting_as(&user)
        .form([("confirmed", "1"), ("original_name", "Club")])
        .await
        .assert_redirect_to("/library");
    app.assert_model_missing(&club).await;
    let want = user
        .shelves()
        .filter(Shelf::default_kind.eq(DefaultShelf::WantToRead))
        .first_or_fail()
        .await?;
    assert_eq!(want.library_entries().count().await?, 2);
    for entry in entries {
        let moved = LibraryEntry::find_or_fail(entry.id).await?;
        assert_eq!(moved.shelf_id, want.id);
        assert_eq!(moved.note, entry.note);
        assert_eq!(moved.rating, entry.rating);
        assert_eq!(*moved.metadata_snapshot, *entry.metadata_snapshot);
        app.patch(format!("/entries/{}/shelf", entry.id))
            .acting_as(&user)
            .form([("from_shelf_id", want.id), ("shelf_id", club.id)])
            .await
            .assert_invalid(&["shelf_id"]);
    }
    Ok(())
}
