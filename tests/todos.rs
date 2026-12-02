use app::models::{Priority, Todo};
use laravel::testing::prelude::*;

#[laravel::test]
async fn todos_can_be_listed_and_filtered(app: Application) -> laravel::Result<()> {
    let low_done = Todo::factory().priority(Priority::Low).done().create().await?;
    let normal_pending = Todo::factory().create().await?;
    let high_pending = Todo::factory().priority(Priority::High).create().await?;

    app.get("/api/v1/todos")
        .await
        .assert_ok()
        .assert_json_count(3)
        .assert_json(json!([
            { "id": low_done.id, "priority": "low", "done": true },
            { "id": normal_pending.id, "priority": "normal", "done": false },
            { "id": high_pending.id, "priority": "high", "done": false },
        ]));

    app.get("/api/v1/todos?done=true")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json(json!([{ "id": low_done.id, "done": true }]));

    app.get("/api/v1/todos?priority=high")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json(json!([{ "id": high_pending.id, "priority": "high" }]));

    app.get("/api/v1/todos?done=false&priority=normal")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json(json!([{ "id": normal_pending.id }]));

    Ok(())
}

#[laravel::test]
async fn a_single_todo_can_be_shown(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().priority(Priority::High).create().await?;

    app.get(format!("/api/v1/todos/{}", todo.id))
        .await
        .assert_ok()
        .assert_json(json!({
            "id": todo.id,
            "title": todo.title,
            "priority": "high",
            "done": false,
        }));

    app.get("/api/v1/todos/999999").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn todos_can_be_created_with_defaults_and_validated(app: Application) -> laravel::Result<()> {
    app.post("/api/v1/todos")
        .json(json!({ "title": "Write API tests" }))
        .await
        .assert_created()
        .assert_json(json!({
            "title": "Write API tests",
            "priority": "normal",
            "done": false,
        }));

    app.post("/api/v1/todos")
        .json(json!({ "title": "Ship release", "priority": "high" }))
        .await
        .assert_created()
        .assert_json(json!({
            "title": "Ship release",
            "priority": "high",
            "done": false,
        }));

    app.assert_database_has(
        "todos",
        json!({ "title": "Ship release", "priority": "high", "done": false }),
    )
    .await;

    app.post("/api/v1/todos")
        .json(json!({ "title": "ab" }))
        .await
        .assert_status(422)
        .assert_invalid(&["title"]);

    app.post("/api/v1/todos")
        .json(json!({ "title": "Valid title", "priority": "urgent" }))
        .await
        .assert_status(422)
        .assert_invalid(&["priority"]);

    Ok(())
}

#[laravel::test]
async fn todos_can_be_replaced_with_put(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.put(format!("/api/v1/todos/{}", todo.id))
        .json(json!({
            "title": "Updated title",
            "priority": "high",
            "done": true,
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "id": todo.id,
            "title": "Updated title",
            "priority": "high",
            "done": true,
        }));

    app.assert_database_has(
        "todos",
        json!({
            "id": todo.id,
            "title": "Updated title",
            "priority": "high",
            "done": true,
        }),
    )
    .await;

    app.put(format!("/api/v1/todos/{}", todo.id))
        .json(json!({ "title": "Only title" }))
        .await
        .assert_status(422)
        .assert_invalid(&["priority", "done"]);

    app.put("/api/v1/todos/999999")
        .json(json!({
            "title": "Updated title",
            "priority": "high",
            "done": true,
        }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn todos_can_be_partially_updated_with_patch(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().priority(Priority::Low).create().await?;

    app.patch(format!("/api/v1/todos/{}", todo.id))
        .json(json!({ "done": true }))
        .await
        .assert_ok()
        .assert_json(json!({
            "id": todo.id,
            "title": todo.title,
            "priority": "low",
            "done": true,
        }));

    app.patch(format!("/api/v1/todos/{}", todo.id))
        .json(json!({ "title": "Patched title", "priority": "high" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "id": todo.id,
            "title": "Patched title",
            "priority": "high",
            "done": true,
        }));

    app.patch(format!("/api/v1/todos/{}", todo.id))
        .json(json!({ "title": "no" }))
        .await
        .assert_status(422)
        .assert_invalid(&["title"]);

    app.patch("/api/v1/todos/999999")
        .json(json!({ "done": true }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn todos_can_be_deleted(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.delete(format!("/api/v1/todos/{}", todo.id))
        .await
        .assert_no_content();

    app.assert_model_missing(&todo).await;
    app.delete("/api/v1/todos/999999").await.assert_not_found();

    Ok(())
}
