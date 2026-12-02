use laravel::{auth::Authenticate, prelude::*};
use serde_json::json;

use crate::http::handlers::{session, todo_order, todos, user};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/session", session::store);
    // Open to guests so a tab whose session already expired can still log out cleanly.
    route.delete("/session", session::destroy);
    route.get("/user", user::show);

    route.middleware(Authenticate).group(|route| {
        route.prefix("/todos").group(|route| {
            route.get("/", todos::index);
            route.post("/", todos::store);
            route.put("/order", todo_order::update);
            route.put("/{todo}", todos::update);
            route.delete("/{todo}", todos::destroy);
        });
    })
}
