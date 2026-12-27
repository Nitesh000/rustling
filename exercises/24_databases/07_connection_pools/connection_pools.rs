// connection_pools: Sharing a few connections
//
// Opening a database connection is slow, so a service keeps some of them open
// in a pool. A task borrows one, and gives it back when it drops it:
//
//     let mut conn = pool.acquire().await?;    // waits until one is free
//     sqlx::query("...").execute(&mut *conn).await?;
//     sqlx::query("...").execute(&pool).await?;    // borrows for one query
//
// `pool.begin()` borrows a connection too, until the transaction ends.
//
// Pools for in-memory databases need care. Such a database lives inside its
// connection. Each connection has its own, and it is gone when the connection
// closes. A pool closes connections that are idle or old, 10 and 30 minutes by
// default (`idle_timeout`, `max_lifetime`).
//
// Two bugs were reported. Tests with this in-memory pool fail now and then
// with "no such table". And in production, with a pool for a real database,
// everything stops for a while under load, and then come errors: "pool timed
// out while waiting for an open connection".
//
// YOUR TASK: find both causes, and repair `memory_pool` and `sign_up`. A
// failed sign-up must still leave nothing behind.
//
// Check it:  cargo run -- check connection_pools
// Stuck?     cargo run -- hint connection_pools

use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Result, SqlitePool};

/// A pool for an empty in-memory database with our tables.
pub async fn memory_pool() -> Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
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

async fn write_audit(pool: &SqlitePool, message: &str) -> Result<()> {
    sqlx::query("INSERT INTO audit (message) VALUES (?)").bind(message).execute(pool).await?;
    Ok(())
}

/// Stores a user and a line in the audit log, both or none. Returns the id.
pub async fn sign_up(pool: &SqlitePool, email: &str) -> Result<i64> {
    let mut tx = pool.begin().await?;
    let done = sqlx::query("INSERT INTO users (email) VALUES (?)").bind(email).execute(&mut *tx).await?;
    write_audit(pool, &format!("signed up: {email}")).await?;
    tx.commit().await?;
    Ok(done.last_insert_rowid())
}
