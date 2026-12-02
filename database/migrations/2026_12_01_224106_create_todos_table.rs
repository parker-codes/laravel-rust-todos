use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("todos", |table| {
            table.uuid("id").primary();
            table.string("title").length(250).index();
            table.timestamp("completed_at").nullable();
            table.timestamps();
        })
        .await
}
