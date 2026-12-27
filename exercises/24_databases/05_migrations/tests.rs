use migrations::update_database;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{SqlSafeStr, SqlitePool};

const RELEASED: &str = include_str!("released/0001_create_users.sql");

async fn empty() -> SqlitePool {
    SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap()
}

/// A database that version 1 of the service created and that has been in use.
async fn production() -> SqlitePool {
    let pool = empty().await;
    let v1 = Migration::new(1, "create users".into(), MigrationType::Simple, RELEASED.into_sql_str(), false);
    Migrator::with_migrations(vec![v1]).run(&pool).await.unwrap();
    sqlx::query("INSERT INTO users (name, projects) VALUES ('Ada', 11), ('Bo', 10), ('Cy', 0)")
        .execute(&pool)
        .await
        .unwrap();
    pool
}

async fn plans(pool: &SqlitePool) -> Vec<(String, String)> {
    sqlx::query_as("SELECT name, plan FROM users ORDER BY name").fetch_all(pool).await.expect("reading the column `plan`")
}

fn pairs(p: &[(&str, &str)]) -> Vec<(String, String)> {
    p.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

#[tokio::test]
async fn production_can_be_updated() {
    let pool = production().await;
    if let Err(e) = update_database(&pool).await {
        panic!("the service doesn't start on the production database: {e}");
    }
    assert_eq!(plans(&pool).await, pairs(&[("Ada", "pro"), ("Bo", "free"), ("Cy", "free")]));
}

#[tokio::test]
async fn a_new_database_works_too() {
    let pool = empty().await;
    update_database(&pool).await.unwrap();
    sqlx::query("INSERT INTO users (name) VALUES ('Dee')").execute(&pool).await.expect("`plan` needs a default");
    assert_eq!(plans(&pool).await, pairs(&[("Dee", "free")]));
}

#[tokio::test]
async fn the_plan_is_never_null() {
    let pool = empty().await;
    update_database(&pool).await.unwrap();
    let r = sqlx::query("INSERT INTO users (name, plan) VALUES ('Eve', NULL)").execute(&pool).await;
    assert!(r.is_err(), "the database accepted a user without a plan");
}

#[tokio::test]
async fn starting_again_changes_nothing() {
    let pool = production().await;
    update_database(&pool).await.unwrap();
    sqlx::query("UPDATE users SET plan = 'free'").execute(&pool).await.unwrap();
    update_database(&pool).await.expect("the service must be able to start twice");
    assert_eq!(
        plans(&pool).await,
        pairs(&[("Ada", "free"), ("Bo", "free"), ("Cy", "free")]),
        "every migration runs only once"
    );
}
