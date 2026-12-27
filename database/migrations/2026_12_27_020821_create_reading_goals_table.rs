use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reading_goals", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.small_integer("year");
            table.integer("target");
            table.timestamps();

            table.unique(["user_id", "year"]);
            table.check("reading_goals_positive_target", col("target").gt(0));
        })
        .await
}
