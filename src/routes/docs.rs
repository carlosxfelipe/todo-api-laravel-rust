use laravel::prelude::*;

use crate::http::handlers::docs;

pub fn routes(route: &mut Router) {
    route.get("/docs", docs::show);
    route.get("/openapi.json", docs::openapi);
}
