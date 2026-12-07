use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("plans", |table| {
            table.id();
            table.string("token_digest").length(64).unique();
            table.timestamp("created_at").use_current();
        })
        .await?;

    tx.schema()
        .create("plan_messages", |table| {
            table.id();
            table.foreign_id("plan_id").constrained();
            table.string("role").length(32);
            table.text("body");
            table.timestamp("created_at").use_current();
            table.index(["plan_id", "id"]);
        })
        .await
}
