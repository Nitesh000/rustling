//! A connection that counts how often it is asked. You don't change this file.

use std::cell::Cell;

use rusqlite::{Connection, Params, Result, Row};

pub struct Db {
    conn: Connection,
    queries: Cell<usize>,
}

impl Db {
    pub fn new(conn: Connection) -> Db {
        Db { conn, queries: Cell::new(0) }
    }

    /// Runs a query and turns every row into a `T`.
    pub fn query<T, P: Params>(&self, sql: &str, params: P, to_t: impl Fn(&Row) -> Result<T>) -> Result<Vec<T>> {
        self.queries.set(self.queries.get() + 1);
        self.conn.prepare(sql)?.query_map(params, |row| to_t(row))?.collect()
    }

    /// How many queries have run so far.
    pub fn queries(&self) -> usize {
        self.queries.get()
    }
}
