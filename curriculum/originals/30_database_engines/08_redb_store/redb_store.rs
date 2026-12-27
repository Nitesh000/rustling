// redb_store: Project: a store on a real engine
//
// redb is a database engine written in Rust. It has what you built in this
// chapter: a B-tree in a file, crash safety, snapshots for readers. A table is
// a sorted map from keys to values, and keys can be tuples:
//
//     const AGES: TableDefinition<(&str, u64), u32> = TableDefinition::new("ages");
//
//     let tx = db.begin_write()?;
//     {
//         let mut ages = tx.open_table(AGES)?;
//         ages.insert(("ada", 1), 36)?;
//     }                                      // close the table, then commit
//     tx.commit()?;
//
// `get` returns a guard, and `.value()` reads it. `range(a..=b)` gives entries
// in order.
//
// An engine knows only keys. "All orders with the status `paid`" would read
// every order, so we keep an index: a second table with the key (status, id).
// It must always fit the first table, so both change in one transaction.
//
// YOUR TASK: write the four functions.
//
// Check it:  cargo run -- check redb_store
// Stuck?     cargo run -- hint redb_store

use std::path::Path;

use redb::{Database, TableDefinition};

/// id -> (customer, status, cents)
pub const ORDERS: TableDefinition<u64, (&str, &str, u64)> = TableDefinition::new("orders");
/// (status, id) -> nothing
pub const BY_STATUS: TableDefinition<(&str, u64), ()> = TableDefinition::new("orders_by_status");

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u64,
    pub customer: String,
    pub status: String,
    pub cents: u64,
}

pub struct Store {
    pub db: Database,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store, redb::Error> {
        let db = Database::create(path)?;
        // Opening a table for writing creates it. Readers need it to exist.
        let tx = db.begin_write()?;
        tx.open_table(ORDERS)?;
        tx.open_table(BY_STATUS)?;
        tx.commit()?;
        Ok(Store { db })
    }

    /// Stores all orders in one transaction. An order with a known id replaces
    /// the old one.
    pub fn put_all(&self, orders: &[Order]) -> Result<(), redb::Error> {
        todo!("store {orders:?} and keep the index right")
    }

    pub fn get(&self, id: u64) -> Result<Option<Order>, redb::Error> {
        todo!("read order {id}")
    }

    /// Changes the status from `from` to `to`. Returns false, and changes
    /// nothing, if there is no such order or its status isn't `from`.
    pub fn change_status(&self, id: u64, from: &str, to: &str) -> Result<bool, redb::Error> {
        todo!("order {id}: {from} -> {to}")
    }

    /// Returns a page of ids with this status in ascending order: at most
    /// `limit`, and only ids larger than `after`. For the first page, `after`
    /// is `None`.
    pub fn ids_with_status(&self, status: &str, after: Option<u64>, limit: usize) -> Result<Vec<u64>, redb::Error> {
        todo!("up to {limit} orders that are {status}, after {after:?}")
    }
}
