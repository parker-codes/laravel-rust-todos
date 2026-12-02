use app::models::{Todo, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn titles_in_order(user: &User) -> laravel::Result<Vec<String>> {
    let todos = user.todos().order_by(Todo::position.asc()).get().await?;

    Ok(todos.into_iter().map(|todo| todo.title).collect())
}

#[laravel::test]
async fn users_can_reorder_their_todos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = create!(user.todos() { title: "First", position: 0 }).await?;
    let second = create!(user.todos() { title: "Second", position: 1 }).await?;
    let third = create!(user.todos() { title: "Third", position: 2 }).await?;

    app.put("/api/todos/order")
        .acting_as(&user)
        .json(json!({ "ids": [third.id, first.id, second.id] }))
        .await
        .assert_ok()
        .assert_json_path("0.title", "Third")
        .assert_json_path("2.title", "Second");

    assert_eq!(titles_in_order(&user).await?, ["Third", "First", "Second"]);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_reorder_todos(app: Application) {
    app.put("/api/todos/order")
        .json(json!({ "ids": [] }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn reordering_an_empty_list_succeeds(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/api/todos/order")
        .acting_as(&user)
        .json(json!({ "ids": [] }))
        .await
        .assert_ok()
        .assert_json(json!([]));

    Ok(())
}

#[laravel::test]
async fn positions_are_compacted_after_a_reorder(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = create!(user.todos() { title: "First", position: 3 }).await?;
    let second = create!(user.todos() { title: "Second", position: 9 }).await?;

    app.put("/api/todos/order")
        .acting_as(&user)
        .json(json!({ "ids": [second.id, first.id] }))
        .await
        .assert_ok();

    let positions: Vec<i64> = user
        .ordered_todos()
        .get()
        .await?
        .iter()
        .map(|todo| todo.position)
        .collect();
    assert_eq!(positions, [0, 1]);

    Ok(())
}

#[laravel::test]
async fn unlisted_todos_keep_their_order_after_the_listed_ones(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(user.todos() { title: "First", position: 0 }).await?;
    create!(user.todos() { title: "Second", position: 1 }).await?;
    let third = create!(user.todos() { title: "Third", position: 2 }).await?;

    app.put("/api/todos/order")
        .acting_as(&user)
        .json(json!({ "ids": [third.id] }))
        .await
        .assert_ok();

    assert_eq!(titles_in_order(&user).await?, ["Third", "First", "Second"]);

    Ok(())
}

#[laravel::test]
async fn the_order_cannot_repeat_a_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = create!(user.todos() { title: "First", position: 0 }).await?;
    create!(user.todos() { title: "Second", position: 1 }).await?;

    app.put("/api/todos/order")
        .acting_as(&user)
        .json(json!({ "ids": [first.id, first.id] }))
        .await
        .assert_invalid(&["ids"]);

    assert_eq!(titles_in_order(&user).await?, ["First", "Second"]);

    Ok(())
}

#[laravel::test]
async fn reordering_ignores_another_users_todos(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let mine = create!(intruder.todos() { title: "Mine", position: 0 }).await?;
    create!(owner.todos() { title: "First", position: 0 }).await?;
    let theirs = create!(owner.todos() { title: "Second", position: 1 }).await?;

    app.put("/api/todos/order")
        .acting_as(&intruder)
        .json(json!({ "ids": [theirs.id, mine.id] }))
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.title", "Mine");

    assert_eq!(titles_in_order(&owner).await?, ["First", "Second"]);
    let theirs = Todo::find(theirs.id).await?.expect("todo exists");
    assert_eq!(theirs.position, 1);

    Ok(())
}
