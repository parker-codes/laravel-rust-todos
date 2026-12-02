use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("todos", |table| {
            table.integer("position").default(0);

            table.index(["user_id", "position"]);
        })
        .await?;

    // Keeps the old newest-first order for existing todos...
    db::query!(
        tx,
        "UPDATE todos SET position = (
            SELECT COUNT(*) FROM todos AS newer
            WHERE newer.user_id = todos.user_id AND newer.created_at > todos.created_at
        )"
    )
    .update()
    .await?;

    Ok(())
}
