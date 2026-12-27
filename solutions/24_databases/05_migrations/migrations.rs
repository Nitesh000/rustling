// migrations: Changing a live database (one possible solution)
//
// The work is in the .sql files: 0001 is again exactly what was released, and
// the change moved to 0002. A migration that has been released is history. You
// never edit it, you add another one.

use sqlx::SqlitePool;

/// Runs at every start of the service.
pub async fn update_database(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}
