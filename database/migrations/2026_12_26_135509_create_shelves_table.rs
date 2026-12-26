use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shelves", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table
                .enumeration("default_kind", ["want_to_read", "currently_reading", "read"])
                .nullable();
            table.integer("position");
            table.timestamps();

            table.check("shelves_position_nonnegative", col("position").ge(0));
            table.unique(["user_id", "default_kind"]);
            table.unique(["user_id", "id"]);
            table.index(["user_id", "position", "id"]);
        })
        .await
}
