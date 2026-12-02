use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{session, todos, user};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/session", session::store);
    route.get("/user", user::show);

    route.middleware(Authenticate).group(|route| {
        route.delete("/session", session::destroy);
    });

    route.prefix("/todos").group(|route| {
        route.get("/", todos::index);
        route.post("/", todos::store);
        route.put("/{todo}", todos::update);
        route.delete("/{todo}", todos::destroy);
    });
}
