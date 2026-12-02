use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::User;

/// The logged-in user, or `null` for guests, so the frontend can check without a 401.
pub async fn show(auth: Auth<User>) -> laravel::Result<Json<Option<User>>> {
    Ok(Json(auth.user().await?))
}
