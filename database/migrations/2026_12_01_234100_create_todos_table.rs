use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("todos", |table| {
            table.id();
            table.string("title");
            table
                .enumeration("priority", ["low", "normal", "high"])
                .default("normal");
            table.boolean("done").default(false);
            table.timestamps();
        })
        .await
}
