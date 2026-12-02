use laravel::prelude::*;

use crate::http::handlers::docs;

pub fn routes(route: &mut Router) {
    route.redirect("/docs", "/api/v1/docs");
    route.get("/api/v1/docs", docs::show);
    route.get("/api/v1/openapi.json", docs::openapi);
}
