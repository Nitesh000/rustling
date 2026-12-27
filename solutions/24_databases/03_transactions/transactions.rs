// transactions: All or nothing (one possible solution)

use rusqlite::{Connection, params};

#[derive(Debug)]
pub enum OrderError {
    UnknownProduct(String),
    /// Fewer pieces in stock than ordered.
    OutOfStock(String),
    Database(rusqlite::Error),
}

impl From<rusqlite::Error> for OrderError {
    fn from(e: rusqlite::Error) -> Self {
        OrderError::Database(e)
    }
}

pub fn create_tables(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE products (name TEXT PRIMARY KEY, stock INTEGER NOT NULL CHECK (stock >= 0));
        CREATE TABLE orders (id INTEGER PRIMARY KEY, customer TEXT NOT NULL);
        CREATE TABLE items (order_id INTEGER NOT NULL, product TEXT NOT NULL, pieces INTEGER NOT NULL);",
    )
}

/// Creates an order and takes its items out of the stock. Returns its id.
pub fn place_order(
    conn: &mut Connection,
    customer: &str,
    items: &[(&str, u32)],
) -> Result<i64, OrderError> {
    // Every early return below drops `tx`, and that rolls everything back.
    let tx = conn.transaction()?;
    tx.execute("INSERT INTO orders (customer) VALUES (?1)", [customer])?;
    let order_id = tx.last_insert_rowid();

    for &(product, pieces) in items {
        let changed = tx.execute(
            "UPDATE products SET stock = stock - ?2 WHERE name = ?1 AND stock >= ?2",
            params![product, pieces],
        )?;
        if changed == 0 {
            // No row matched. That has two possible reasons, so ask which.
            let known: bool =
                tx.query_row("SELECT EXISTS (SELECT 1 FROM products WHERE name = ?1)", [product], |r| r.get(0))?;
            let product = product.to_string();
            return Err(if known { OrderError::OutOfStock(product) } else { OrderError::UnknownProduct(product) });
        }
        tx.execute(
            "INSERT INTO items (order_id, product, pieces) VALUES (?1, ?2, ?3)",
            params![order_id, product, pieces],
        )?;
    }
    tx.commit()?;
    Ok(order_id)
}
