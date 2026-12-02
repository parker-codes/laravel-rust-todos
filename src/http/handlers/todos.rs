use crate::models::{Todo, TodoPolicy, User};
use laravel::model::{create, update};
use laravel::{now, prelude::*};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Todo>>> {
    let todos = user.ordered_todos().get().await?;

    Ok(Json(todos))
}

#[laravel::input(fills = Todo)]
#[validate(authenticated)]
pub struct NewTodo {
    #[validate(required, max_length(250))]
    title: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(new_todo): Valid<NewTodo>,
) -> laravel::Result<Json<Todo>> {
    let last: Option<i64> = user.todos().max(Todo::position).await?;
    let position = last.map_or(0, |last| last + 1);
    let todo = create!(user.todos() { position, ..new_todo }).await?;

    Ok(Json(todo))
}

#[laravel::input]
#[validate(authorize(TodoPolicy::update, route("todo")))]
pub struct EditTodo {
    #[validate(max_length(250))]
    title: Option<String>,
    completed: Option<bool>,
}

pub async fn update(mut todo: Todo, Valid(updates): Valid<EditTodo>) -> laravel::Result<Json<Todo>> {
    let title = updates.title.unwrap_or_else(|| todo.title.clone());
    let completed_at = match updates.completed {
        Some(true) => todo.completed_at.or_else(|| Some(now().timestamp())),
        Some(false) => None,
        None => todo.completed_at,
    };

    update!(todo { title, completed_at }).await?;

    Ok(Json(todo))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, todo: Todo) -> laravel::Result<()> {
    user.authorize(TodoPolicy::delete, &todo).await?;
    todo.delete().await
}
