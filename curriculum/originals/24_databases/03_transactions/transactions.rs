// transactions: All or nothing
//
// Without a transaction, every SQL statement is saved the moment it ends. If
// the second of two statements fails, the first one stays.
//
//     let tx = conn.transaction()?;    // needs `&mut Connection`
//     tx.execute("...", [])?;          // use tx like a connection
//     tx.commit()?;                    // now everything counts
//
// If `tx` is dropped before `commit`, for example because `?` left the
// function, all its changes are undone.
//
// A shop reported two problems: the stock goes down although the customer got
// an error, and some orders have no items.
//
// YOUR TASK: find out why, and repair `place_order`. An order for a product
// that doesn't exist is an error too: `OrderError::UnknownProduct`.
//
// Check it:  cargo run -- check transactions
// Stuck?     cargo run -- hint transactions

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
    conn.execute("INSERT INTO orders (customer) VALUES (?1)", [customer])?;
    let order_id = conn.last_insert_rowid();

    for &(product, pieces) in items {
        let changed = conn.execute(
            "UPDATE products SET stock = stock - ?2 WHERE name = ?1 AND stock >= ?2",
            params![product, pieces],
        )?;
        if changed == 0 {
            return Err(OrderError::OutOfStock(product.to_string()));
        }
        conn.execute(
            "INSERT INTO items (order_id, product, pieces) VALUES (?1, ?2, ?3)",
            params![order_id, product, pieces],
        )?;
    }
    Ok(order_id)
}
