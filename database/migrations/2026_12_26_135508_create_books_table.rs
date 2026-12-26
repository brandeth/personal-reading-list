use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("books", |table| {
            table.id();
            table.string("source_work_id").nullable().unique();
            table.string("source_edition_id").nullable().unique();
            table.text("title");
            table.jsonb("contributors");
            table.string("isbn10").length(10).nullable();
            table.string("isbn13").length(13).nullable();
            table.text("cover_url").nullable();
            table.text("publisher").nullable();
            table.text("description").nullable();
            table.integer("page_count").nullable();
            table.jsonb("genres");
            table.string("published_date").nullable();
            table.timestamps();

            table.check("books_page_count_positive", col("page_count").gt(0));
        })
        .await
}
