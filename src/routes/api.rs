use crate::http::handlers::todos;
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/todos").group(|route| {
        route.get("/", todos::index);
        route.post("/", todos::store);
        route.put("/{todo}", todos::update);
        route.delete("/{todo}", todos::destroy);
    });
}
