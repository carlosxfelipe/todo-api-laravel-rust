use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

#[model]
pub struct Todo {
    pub id: i64,
    pub title: String,
    #[default]
    pub priority: Priority,
    #[default]
    pub done: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Todo)]
pub struct TodoFactory;

impl TodoFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Todo> {
        create!(Todo {
            title: fake.sentence(),
            priority: Priority::Normal,
            done: false,
        })
    }

    pub fn priority(self, priority: Priority) -> Self {
        self.state(move |todo, _| todo.priority(priority))
    }

    pub fn done(self) -> Self {
        self.state(|todo, _| todo.done(true))
    }
}
