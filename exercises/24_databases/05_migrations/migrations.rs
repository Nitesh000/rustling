// migrations: Changing a live database
//
// A migration is a small SQL file that changes the tables. The files are
// numbered, and the database remembers which ones it has already run, together
// with a checksum of each. `run` executes only the new ones:
//
//     migrations/0001_create_users.sql
//     migrations/0002_add_something.sql
//     sqlx::migrate!().run(&pool).await?;     // the files are built in
//
// Version 1 of our service is in production, with real users in its database.
// It was released with the file released/0001_create_users.sql. For version 2,
// a colleague needed a new column, and changed a file in migrations/. On an
// empty test database everything is fine. In production, the service refuses
// to start.
//
// YOUR TASK: make the update work for a new database and for the one in
// production. In the end, `users` has a column `plan` that is never NULL. New
// and old users have the plan 'free', but whoever has more than 10 projects
// today gets 'pro'. You only need the two .sql files in migrations/.
//
// Check it:  cargo run -- check migrations
// Stuck?     cargo run -- hint migrations

use sqlx::SqlitePool;

/// Runs at every start of the service.
pub async fn update_database(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}
