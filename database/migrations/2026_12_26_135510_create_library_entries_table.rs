use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("library_entries", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("book_id").constrained().restrict_on_delete();
            table.foreign_id("shelf_id");
            table.jsonb("metadata_snapshot");
            table.date("finished_on").nullable();
            table.small_integer("rating").nullable();
            table.text("note").nullable();
            table.timestamps();

            table.unique(["user_id", "book_id"]);
            table
                .foreign(["user_id", "shelf_id"])
                .references("shelves", ["user_id", "id"])
                .no_action_on_delete();
            table.check("library_entries_rating_range", col("rating").between(1, 5));
            table.index("book_id");
            table.index(["user_id", "shelf_id", "created_at", "id"]);
            table.index(["user_id", "created_at", "id"]);
            table.index(["user_id", "finished_on", "id"]);
            table.index(["user_id", "rating", "id"]);
        })
        .await?;

    // Sort by the edition the reader saved, even if the catalog changes later.
    tx.query(
        "CREATE INDEX library_entries_title_index
         ON library_entries (user_id, lower(metadata_snapshot ->> 'title'), id)",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE INDEX library_entries_author_index
         ON library_entries (user_id, lower(metadata_snapshot -> 'contributors' ->> 0), id)",
    )
    .statement()
    .await?;

    Ok(())
}
