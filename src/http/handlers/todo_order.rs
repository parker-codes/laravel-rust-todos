use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::{Todo, User};

#[laravel::input]
#[validate(authenticated)]
pub struct TodoOrder {
    #[validate(bail, max_items(1000), distinct)]
    ids: Vec<Uuid>,
}

/// Unknown ids are skipped and unlisted todos keep their order at the end, so a briefly stale list still applies.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(order): Valid<TodoOrder>,
) -> laravel::Result<Json<Vec<Todo>>> {
    db::transaction(async |_tx| {
        let todos = user.ordered_todos().get().await?;
        let current: HashMap<Uuid, i64> = todos.iter().map(|todo| (todo.id, todo.position)).collect();
        let listed: HashSet<Uuid> = order.ids.iter().copied().collect();

        let owned_listed = order.ids.iter().copied().filter(|id| current.contains_key(id));
        let unlisted = todos.iter().map(|todo| todo.id).filter(|id| !listed.contains(id));

        for (position, id) in (0_i64..).zip(owned_listed.chain(unlisted)) {
            if current[&id] != position {
                update!(user.todos().filter(Todo::id.eq(id)) { position }).await?;
            }
        }

        Ok(())
    })
    .await?;

    Ok(Json(user.ordered_todos().get().await?))
}
