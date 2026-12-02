use crate::models::Todo;
use laravel::model::{create, update};
use laravel::{now, prelude::*};

// TODO: Implement user login and get user.todos
pub async fn index() -> laravel::Result<Json<Vec<Todo>>> {
    // TODO: Sort by priority instead
    let todos = Todo::query().order_by(Todo::created_at.desc()).get().await?;

    return Ok(Json(todos));
}

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct NewTodo {
    #[validate(required, max_length(250))]
    title: String,
}

pub async fn store(Valid(new_todo): Valid<NewTodo>) -> laravel::Result<Json<Todo>> {
    let todo = create!(Todo { title: new_todo.title }).await?;

    Ok(Json(todo))
}

#[laravel::input]
#[validate(anyone)]
pub struct EditTodo {
    #[validate(max_length(250))]
    title: Option<String>,
    completed: Option<bool>,
}

pub async fn update(mut todo: Todo, Valid(updates): Valid<EditTodo>) -> laravel::Result<Json<Todo>> {
    let title = updates.title.unwrap_or_else(|| todo.title.clone());
    let completed_at = match updates.completed {
        Some(true) => todo.completed_at.clone().or_else(|| Some(now().timestamp())),
        Some(false) => None,
        None => todo.completed_at.clone(),
    };

    update!(todo { title, completed_at }).await?;

    Ok(Json(todo))
}

pub async fn destroy(todo: Todo) -> laravel::Result<()> {
    todo.delete().await
}
