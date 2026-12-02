use laravel::prelude::*;

use crate::http::handlers::todo_pages;

pub fn routes(route: &mut Router) {
    route.get("/", todo_pages::index);
    route.post("/todos", todo_pages::store);
    route.patch("/todos/{todo}", todo_pages::update);
    route.delete("/todos/{todo}", todo_pages::destroy);

    route.fallback(async || laravel::abort(404));
}
