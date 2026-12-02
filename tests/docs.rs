use app::support::scalar::{DEFAULT_CDN, DEFAULT_SRI};
use laravel::testing::prelude::*;

#[laravel::test]
async fn docs_redirects_to_v1_docs(app: Application) {
    app.get("/docs").await.assert_redirect_to("/api/v1/docs");
}

#[laravel::test]
async fn docs_renders_scalar_ui_with_security_headers(app: Application) {
    app.get("/api/v1/docs")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("x-frame-options", "DENY")
        .assert_header("referrer-policy", "no-referrer")
        .assert_header_contains("content-security-policy", "cdn.jsdelivr.net")
        .assert_see_html("<title>Todo API</title>")
        .assert_see_html(r#"data-url="/api/v1/openapi.json""#)
        .assert_see_html(&format!(r#"src="{DEFAULT_CDN}""#))
        .assert_see_html(&format!(r#"integrity="{DEFAULT_SRI}""#))
        .assert_see_html("&#34;theme&#34;:&#34;fastify&#34;")
        .assert_see_html("&#34;layout&#34;:&#34;classic&#34;");
}

#[laravel::test]
async fn openapi_spec_documents_todo_routes(app: Application) {
    app.get("/api/v1/openapi.json")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/json")
        .assert_header("x-content-type-options", "nosniff")
        .assert_json(json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Todo API",
                "version": "1.0.0"
            },
            "servers": [
                {
                    "url": "/api/v1",
                    "description": "API v1"
                }
            ],
            "paths": {
                "/todos": {
                    "get": { "operationId": "listTodos" },
                    "post": { "operationId": "createTodo" }
                },
                "/todos/{todo}": {
                    "get": { "operationId": "showTodo" },
                    "put": { "operationId": "updateTodo" },
                    "patch": { "operationId": "patchTodo" },
                    "delete": { "operationId": "destroyTodo" }
                },
                "/version": {
                    "get": { "operationId": "apiVersion" }
                }
            }
        }));
}
