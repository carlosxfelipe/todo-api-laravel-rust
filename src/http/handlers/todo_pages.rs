use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::todos::{PatchTodo, StoreTodo};
use crate::models::Todo;

pub async fn index() -> laravel::Result<Page> {
    let todos = Todo::query().order_by(Todo::id.desc()).get().await?;

    Ok(inertia::render("Todos/Index", props! { todos }))
}

pub async fn store(Valid(input): Valid<StoreTodo>) -> laravel::Result<Redirect> {
    let priority = input.priority.unwrap_or_default();
    create!(Todo { priority, ..input }).await?;
    inertia::flash("toast", "Task created.")?;

    Ok(Redirect::back())
}

pub async fn update(mut todo: Todo, Valid(input): Valid<PatchTodo>) -> laravel::Result<Redirect> {
    update!(todo { ..input }).await?;
    inertia::flash("toast", "Task updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(todo: Todo) -> laravel::Result<Redirect> {
    todo.delete().await?;
    inertia::flash("toast", "Task deleted.")?;

    Ok(Redirect::back())
}
