use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("course_documents", |table| {
        table.id();
        table.big_integer("tenant_id");
        table.string("source");
        table.string("framework_version");
        table.string("embedding_model");
        table.integer("chunk");
        table.text("body");
        table.text("embedding");
        table.unique(["tenant_id","source","framework_version","embedding_model","chunk"])
            .name("course_documents_identity");
    }).await
}
