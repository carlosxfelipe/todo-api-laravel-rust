use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::{Priority, Todo};

#[laravel::query]
pub struct TodoFilters {
    pub done: Option<bool>,
    pub priority: Option<Priority>,
}

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct StoreTodo {
    #[validate(
        required.message("Title is required."),
        min_length(3).message("Title must be at least 3 characters."),
        max_length(255)
    )]
    pub title: String,
    #[fill(skip)]
    #[validate(invalid = "Priority must be low, normal, or high.")]
    pub priority: Option<Priority>,
}

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct UpdateTodo {
    #[validate(
        required.message("Title is required."),
        min_length(3).message("Title must be at least 3 characters."),
        max_length(255)
    )]
    pub title: String,
    #[validate(
        required.message("Priority is required."),
        invalid = "Priority must be low, normal, or high."
    )]
    pub priority: Priority,
    #[validate(required)]
    pub done: bool,
}

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct PatchTodo {
    #[validate(
        required,
        min_length(3).message("Title must be at least 3 characters."),
        max_length(255)
    )]
    pub title: Sometimes<String>,
    #[validate(required, invalid = "Priority must be low, normal, or high.")]
    pub priority: Sometimes<Priority>,
    #[validate(required)]
    pub done: Sometimes<bool>,
}

pub async fn index(Query(filters): Query<TodoFilters>) -> laravel::Result<Json<Vec<Todo>>> {
    let todos = Todo::query()
        .when_some(filters.done, |query, done| query.filter(Todo::done.eq(done)))
        .when_some(filters.priority, |query, priority| {
            query.filter(Todo::priority.eq(priority))
        })
        .order_by(Todo::id.asc())
        .get()
        .await?;

    Ok(Json(todos))
}

pub async fn show(todo: Todo) -> Json<Todo> {
    Json(todo)
}

pub async fn store(Valid(input): Valid<StoreTodo>) -> laravel::Result<Created<Todo>> {
    let priority = input.priority.unwrap_or_default();
    let todo = create!(Todo { priority, ..input }).await?;

    Ok(Created(todo))
}

pub async fn update(mut todo: Todo, Valid(input): Valid<UpdateTodo>) -> laravel::Result<Json<Todo>> {
    update!(todo { ..input }).await?;

    Ok(Json(todo))
}

pub async fn patch(mut todo: Todo, Valid(input): Valid<PatchTodo>) -> laravel::Result<Json<Todo>> {
    update!(todo { ..input }).await?;

    Ok(Json(todo))
}

pub async fn destroy(todo: Todo) -> laravel::Result<NoContent> {
    todo.delete().await?;

    Ok(NoContent)
}
