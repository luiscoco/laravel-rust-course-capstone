use laravel::db::AnyTransaction;
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tool_outbox", |table| {
            table.id();
            table.string("request_id").unique();
            table.json("payload");
            table.string("state").default("pending");
            table.timestamps();
        })
        .await
}
