use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Priority, Todo, User};

#[seeder]
pub async fn todos() -> laravel::Result<()> {
    if Todo::query().count().await? > 0 {
        return Ok(());
    }

    create!([
        Todo {
            title: "Update README badges",
            priority: Priority::Low,
            done: true,
        },
        Todo {
            title: "Review pull requests",
            priority: Priority::Normal,
            done: false,
        },
        Todo {
            title: "Deploy release v2.0",
            priority: Priority::High,
            done: false,
        },
    ])
    .await?;

    Ok(())
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    todos().await?;

    Ok(())
}
