use laravel::db::AnyTransaction;
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().ensure_vector_extension().await?;
    tx.schema()
        .create("documents", |table| {
            table.id();
            table.text("body");
            table.vector("embedding", 1536).index();
        })
        .await
}
