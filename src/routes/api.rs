use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::todos;

pub fn routes(route: &mut Router) {
    route.get("/api/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/todos", todos::index);
    route.post("/todos", todos::store);
    route.get("/todos/{todo}", todos::show);
    route.put("/todos/{todo}", todos::update);
    route.patch("/todos/{todo}", todos::patch);
    route.delete("/todos/{todo}", todos::destroy);
}
