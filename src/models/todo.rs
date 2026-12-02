use crate::models::User;
use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Todo {
    #[key]
    pub id: Uuid,
    pub user_id: Uuid,
    pub title: String,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub completed_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct TodoPolicy;

#[policy]
impl TodoPolicy {
    pub fn update(user: &User, todo: &Todo) -> Access {
        Self::owns(user, todo)
    }

    pub fn delete(user: &User, todo: &Todo) -> Access {
        Self::owns(user, todo)
    }
}

impl TodoPolicy {
    fn owns(user: &User, todo: &Todo) -> Access {
        if user.id == todo.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
