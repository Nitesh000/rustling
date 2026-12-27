use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection, EntityTrait};
use sea_orm_entities::{add_points, customer, register, rename, totals};

async fn db() -> DatabaseConnection {
    let mut options = ConnectOptions::new("sqlite::memory:");
    options.max_connections(1);
    let db = Database::connect(options).await.unwrap();
    db.execute_unprepared(
        "CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT NOT NULL, points INTEGER NOT NULL);
        CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER NOT NULL REFERENCES customers, cents INTEGER NOT NULL);",
    )
    .await
    .unwrap();
    db
}

async fn read(db: &DatabaseConnection, id: i32) -> customer::Model {
    customer::Entity::find_by_id(id).one(db).await.unwrap().unwrap()
}

#[tokio::test]
async fn registers_customers() {
    let db = db().await;
    let ada = register(&db, "Ada").await.unwrap();
    let bo = register(&db, "Bo").await.unwrap();
    assert_eq!((ada.points, ada.id != bo.id), (0, true));
    assert_eq!(read(&db, bo.id).await, bo);
}

#[tokio::test]
async fn renames() {
    let db = db().await;
    let ada = register(&db, "Ada").await.unwrap();
    let other = register(&db, "Bo").await.unwrap();
    let renamed = rename(&db, ada, "Ada L.").await.unwrap();
    assert_eq!(renamed.name, "Ada L.");
    assert_eq!(read(&db, renamed.id).await.name, "Ada L.");
    assert_eq!(read(&db, other.id).await, other);
}

#[tokio::test]
async fn a_rename_keeps_points_that_came_in_between() {
    let db = db().await;
    let old = register(&db, "Ada").await.unwrap();
    // While somebody edits the name in a form, Ada buys something.
    db.execute_unprepared("UPDATE customers SET points = 50").await.unwrap();
    rename(&db, old.clone(), "Ada L.").await.unwrap();
    assert_eq!(read(&db, old.id).await.points, 50, "the rename wrote back the old points");
}

#[tokio::test]
async fn adds_points() {
    let db = db().await;
    let ada = register(&db, "Ada").await.unwrap();
    let bo = register(&db, "Bo").await.unwrap();
    assert!(add_points(&db, ada.id, 5).await.unwrap());
    assert!(add_points(&db, ada.id, 7).await.unwrap());
    assert_eq!(read(&db, ada.id).await.points, 12);
    assert_eq!(read(&db, bo.id).await.points, 0, "only one customer gets the points");
    assert!(!add_points(&db, 99, 5).await.unwrap(), "customer 99 doesn't exist");
}

#[tokio::test]
async fn parallel_points_all_count() {
    let db = db().await;
    let ada = register(&db, "Ada").await.unwrap();
    let tasks: Vec<_> = (0..50)
        .map(|_| {
            let db = db.clone();
            tokio::spawn(async move { add_points(&db, ada.id, 1).await })
        })
        .collect();
    for t in tasks {
        t.await.unwrap().unwrap();
    }
    assert_eq!(read(&db, ada.id).await.points, 50, "read, add, write loses points when tasks overlap");
}

#[tokio::test]
async fn totals_include_customers_without_orders() {
    let db = db().await;
    for name in ["Zoe", "Bo", "Ada"] {
        register(&db, name).await.unwrap();
    }
    db.execute_unprepared(
        "INSERT INTO orders (customer_id, cents) VALUES (3, 250), (1, 2000000000), (3, 50), (1, 2000000000)",
    )
    .await
    .unwrap();
    assert_eq!(
        totals(&db).await.unwrap(),
        [("Zoe".to_string(), 4_000_000_000), ("Bo".to_string(), 0), ("Ada".to_string(), 300)],
        "sorted by id, Bo has ordered nothing, and Zoe's total doesn't fit into an i32"
    );
}
