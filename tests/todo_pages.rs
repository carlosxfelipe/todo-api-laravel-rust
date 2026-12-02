use app::models::{Priority, Todo};
use laravel::testing::prelude::*;

#[laravel::test]
async fn todos_page_renders_existing_todos(app: Application) -> laravel::Result<()> {
    let first = Todo::factory().priority(Priority::High).create().await?;
    let second = Todo::factory().done().create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Todos/Index")
        .has_count("todos", 2)
        .first("todos", |todo| {
            todo.equals("id", second.id)
                .equals("title", &second.title)
                .equals("done", true)
                .etc()
        })
        .contains(
            "todos",
            json!({
                "id": first.id,
                "title": first.title,
                "priority": "high",
                "done": false,
                "created_at": first.created_at,
                "updated_at": first.updated_at,
            }),
        );

    Ok(())
}

#[laravel::test]
async fn todos_can_be_managed_through_inertia_routes(app: Application) -> laravel::Result<()> {
    app.post("/todos")
        .json(json!({ "title": "Build shadcn UI", "priority": "high" }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "todos",
        json!({ "title": "Build shadcn UI", "priority": "high", "done": false }),
    )
    .await;

    let todo = Todo::query().first().await?.unwrap();

    app.patch(format!("/todos/{}", todo.id))
        .json(json!({ "done": true, "title": "Ship shadcn UI" }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "todos",
        json!({ "id": todo.id, "title": "Ship shadcn UI", "done": true }),
    )
    .await;

    app.delete(format!("/todos/{}", todo.id)).await.assert_redirect();

    app.assert_model_missing(&todo).await;

    Ok(())
}
