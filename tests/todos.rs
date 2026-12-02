use app::models::{Todo, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_list_todos(app: Application) {
    app.get("/api/todos").await.assert_unauthorized();
}

#[laravel::test]
async fn users_only_see_their_own_todos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(user.todos() { title: "Mine" }).await?;
    create!(other.todos() { title: "Theirs" }).await?;

    app.get("/api/todos")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.title", "Mine");

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/todos")
        .acting_as(&user)
        .json(json!({ "title": "Buy milk" }))
        .await
        .assert_ok()
        .assert_json_path("title", "Buy milk");

    let todos = user.todos().get().await?;
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].title, "Buy milk");

    Ok(())
}

#[laravel::test]
async fn todos_are_listed_by_position(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(user.todos() { title: "Later", position: 1 }).await?;
    create!(user.todos() { title: "Sooner", position: 0 }).await?;

    app.get("/api/todos")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("0.title", "Sooner")
        .assert_json_path("1.title", "Later");

    Ok(())
}

#[laravel::test]
async fn new_todos_are_added_to_the_bottom(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(user.todos() { title: "Existing", position: 4 }).await?;

    app.post("/api/todos")
        .acting_as(&user)
        .json(json!({ "title": "Newest" }))
        .await
        .assert_ok()
        .assert_json_path("position", 5);

    Ok(())
}

#[laravel::test]
async fn positions_are_counted_per_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(other.todos() { title: "Theirs", position: 7 }).await?;

    app.post("/api/todos")
        .acting_as(&user)
        .json(json!({ "title": "My first" }))
        .await
        .assert_ok()
        .assert_json_path("position", 0);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_create_a_todo(app: Application) -> laravel::Result<()> {
    app.post("/api/todos")
        .json(json!({ "title": "Buy milk" }))
        .await
        .assert_unauthorized();

    assert_eq!(Todo::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_own_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let todo = create!(user.todos() { title: "Buy milk" }).await?;

    app.put(format!("/api/todos/{}", todo.id))
        .acting_as(&user)
        .json(json!({ "title": "Buy oat milk", "completed": true }))
        .await
        .assert_ok()
        .assert_json_path("title", "Buy oat milk");

    let todo = Todo::find(todo.id).await?.expect("todo exists");
    assert_eq!(todo.title, "Buy oat milk");
    assert!(todo.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn users_cannot_update_another_users_todo(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let todo = create!(owner.todos() { title: "Buy milk" }).await?;

    app.put(format!("/api/todos/{}", todo.id))
        .acting_as(&intruder)
        .json(json!({ "title": "Hacked" }))
        .await
        .assert_not_found();

    let todo = Todo::find(todo.id).await?.expect("todo exists");
    assert_eq!(todo.title, "Buy milk");

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_own_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let todo = create!(user.todos() { title: "Buy milk" }).await?;

    app.delete(format!("/api/todos/{}", todo.id))
        .acting_as(&user)
        .await
        .assert_ok();

    app.assert_model_missing(&todo).await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_another_users_todo(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let todo = create!(owner.todos() { title: "Buy milk" }).await?;

    app.delete(format!("/api/todos/{}", todo.id))
        .acting_as(&intruder)
        .await
        .assert_not_found();

    app.assert_model_exists(&todo).await;

    Ok(())
}
