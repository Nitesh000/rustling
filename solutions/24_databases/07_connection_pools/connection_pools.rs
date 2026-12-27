// connection_pools: Sharing a few connections (one possible solution)

use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Result, SqliteConnection, SqlitePool};

/// A pool for an empty in-memory database with our tables.
pub async fn memory_pool() -> Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        // A second connection would be a second, empty database. And if the
        // only connection is ever closed, the data is gone.
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .acquire_timeout(Duration::from_secs(2))
        .connect_with(SqliteConnectOptions::new().in_memory(true))
        .await?;
    sqlx::raw_sql(
        "CREATE TABLE users (id INTEGER PRIMARY KEY, email TEXT NOT NULL UNIQUE);
        CREATE TABLE audit (message TEXT NOT NULL CHECK (length(message) < 60));",
    )
    .execute(&pool)
    .await?;
    Ok(pool)
}

// Taking a connection instead of the pool has two advantages: it works inside
// the caller's transaction, and it never waits for another connection.
async fn write_audit(conn: &mut SqliteConnection, message: &str) -> Result<()> {
    sqlx::query("INSERT INTO audit (message) VALUES (?)").bind(message).execute(conn).await?;
    Ok(())
}

/// Stores a user and a line in the audit log, both or none. Returns the id.
pub async fn sign_up(pool: &SqlitePool, email: &str) -> Result<i64> {
    // With the pool, this function held one connection and waited for a second
    // one. When enough tasks do that at once, all wait for each other.
    let mut tx = pool.begin().await?;
    let done = sqlx::query("INSERT INTO users (email) VALUES (?)").bind(email).execute(&mut *tx).await?;
    write_audit(&mut tx, &format!("signed up: {email}")).await?;
    tx.commit().await?;
    Ok(done.last_insert_rowid())
}
