use rusqlite::Connection;
use transactions::{OrderError, create_tables, place_order};

fn shop() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    create_tables(&conn).unwrap();
    conn.execute("INSERT INTO products VALUES ('lamp', 5), ('chair', 2)", []).unwrap();
    conn
}

fn number(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap()
}

/// Lamps, chairs, orders, items.
fn state(conn: &Connection) -> [i64; 4] {
    [
        number(conn, "SELECT stock FROM products WHERE name = 'lamp'"),
        number(conn, "SELECT stock FROM products WHERE name = 'chair'"),
        number(conn, "SELECT count(*) FROM orders"),
        number(conn, "SELECT count(*) FROM items"),
    ]
}

#[test]
fn a_good_order_is_saved() {
    let mut conn = shop();
    let id = place_order(&mut conn, "Ada", &[("lamp", 2), ("chair", 2)]).unwrap();
    assert!(conn.is_autocommit(), "the transaction is still open");
    assert_eq!(state(&conn), [3, 0, 1, 2], "a transaction without `commit` is undone");
    assert_eq!(number(&conn, "SELECT id FROM orders"), id);
}

#[test]
fn a_failed_order_changes_nothing() {
    let mut conn = shop();
    let r = place_order(&mut conn, "Ada", &[("lamp", 2), ("chair", 3)]);
    assert!(matches!(&r, Err(OrderError::OutOfStock(p)) if p == "chair"), "{r:?}");
    assert_eq!(state(&conn), [5, 2, 0, 0], "lamps, chairs, orders, items: all as before");
}

#[test]
fn the_same_product_twice_counts_twice() {
    let mut conn = shop();
    let r = place_order(&mut conn, "Ada", &[("chair", 1), ("chair", 2)]);
    assert!(matches!(r, Err(OrderError::OutOfStock(_))), "{r:?}");
    assert_eq!(state(&conn), [5, 2, 0, 0]);
}

#[test]
fn an_unknown_product_has_its_own_error() {
    let mut conn = shop();
    let r = place_order(&mut conn, "Ada", &[("lamp", 1), ("sofa", 1)]);
    assert!(matches!(&r, Err(OrderError::UnknownProduct(p)) if p == "sofa"), "{r:?}");
    assert_eq!(state(&conn), [5, 2, 0, 0]);
}

#[test]
fn a_database_error_in_the_middle_changes_nothing() {
    let mut conn = shop();
    conn.execute_batch(
        "CREATE TRIGGER broken BEFORE INSERT ON items WHEN NEW.product = 'chair'
        BEGIN SELECT RAISE(ABORT, 'disk full'); END;",
    )
    .unwrap();
    let r = place_order(&mut conn, "Ada", &[("lamp", 1), ("chair", 1)]);
    assert!(matches!(r, Err(OrderError::Database(_))), "{r:?}");
    assert_eq!(state(&conn), [5, 2, 0, 0]);
}

#[test]
fn the_next_order_works_after_a_failure() {
    let mut conn = shop();
    place_order(&mut conn, "Ada", &[("chair", 9)]).unwrap_err();
    place_order(&mut conn, "Bo", &[("chair", 1)]).unwrap();
    assert_eq!(state(&conn), [5, 1, 1, 1]);
}
