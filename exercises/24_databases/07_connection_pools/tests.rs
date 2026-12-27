use connection_pools::{memory_pool, sign_up};
use sqlx::SqlitePool;

async fn count(pool: &SqlitePool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn every_task_sees_the_same_tables() {
    let pool = memory_pool().await.unwrap();
    let tasks: Vec<_> = (0..20)
        .map(|_| {
            let pool = pool.clone();
            tokio::spawn(async move {
                let mut conn = pool.acquire().await?;
                // Keep the connection while other tasks run.
                tokio::task::yield_now().await;
                sqlx::query_scalar::<_, i64>("SELECT count(*) FROM users").fetch_one(&mut *conn).await
            })
        })
        .collect();
    for t in tasks {
        let r = t.await.unwrap();
        assert!(r.is_ok(), "one of 20 tasks got another database than the others: {}", r.unwrap_err());
    }
}

#[tokio::test]
async fn the_database_lives_as_long_as_the_pool() {
    let pool = memory_pool().await.unwrap();
    let options = pool.options();
    assert_eq!(options.get_idle_timeout(), None, "closing an idle connection would delete all the data");
    assert_eq!(options.get_max_lifetime(), None, "closing an old connection would delete all the data");
}

#[tokio::test]
async fn one_sign_up() {
    let pool = memory_pool().await.unwrap();
    let id = sign_up(&pool, "ada@example.com").await.expect("does sign_up need more than one connection at a time?");
    assert_eq!(id, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM audit WHERE message = 'signed up: ada@example.com'").await, 1);
}

#[tokio::test]
async fn many_sign_ups_at_once() {
    let pool = memory_pool().await.unwrap();
    let tasks: Vec<_> = (0..30)
        .map(|i| {
            let pool = pool.clone();
            tokio::spawn(async move { sign_up(&pool, &format!("user{i}@example.com")).await })
        })
        .collect();
    for t in tasks {
        t.await.unwrap().expect("under load, no task may wait for a connection while it holds one");
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM users").await, 30);
    assert_eq!(count(&pool, "SELECT count(*) FROM audit").await, 30);
}

#[tokio::test]
async fn both_or_none() {
    let pool = memory_pool().await.unwrap();
    // The audit table refuses long messages.
    let email = format!("{}@example.com", "x".repeat(60));
    sign_up(&pool, &email).await.unwrap_err();
    assert_eq!(count(&pool, "SELECT count(*) FROM users").await, 0, "a user without an audit line stayed");

    sign_up(&pool, "bo@example.com").await.unwrap();
    sign_up(&pool, "bo@example.com").await.unwrap_err();
    assert_eq!(count(&pool, "SELECT count(*) FROM audit").await, 1, "an audit line without a user stayed");
}
