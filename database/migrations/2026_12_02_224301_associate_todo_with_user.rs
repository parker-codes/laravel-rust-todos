use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("todos", |table| {
            table
                .foreign_uuid("user_id")
                .index()
                .references("users")
                .column("id")
                .cascade_on_delete();
        })
        .await
}
