// rusqlite_basics: A database in your program
//
// SQLite is a full SQL database in one library. It runs inside your program,
// and `Connection::open_in_memory()` needs no file at all. rusqlite is the
// Rust crate for it. Three methods do most of the work:
//
//     conn.execute("DELETE FROM t WHERE id = ?1", [id])?;       // rows changed
//     conn.query_row("SELECT ...", [id], |row| row.get(0))?;    // one row
//     stmt.query_map([], |row| row.get(0))?;                    // many rows
//
// `?1`, `?2` are places for values. `params![a, b]` passes values of
// different types. `row.get(0)?` reads column 0, and an `Option<T>` reads a
// column that can be NULL.
//
// "No row found" is an error for `query_row`: `Error::QueryReturnedNoRows`.
// For a lookup it is a normal answer, and real errors must stay errors.
//
// YOUR TASK: write the three functions.
//
// Check it:  cargo run -- check rusqlite_basics
// Stuck?     cargo run -- hint rusqlite_basics

use rusqlite::{Connection, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct Contact {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
}

pub fn create_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE contacts (
            id    INTEGER PRIMARY KEY,
            name  TEXT NOT NULL UNIQUE,
            phone TEXT
        );",
    )
}

/// Stores a contact and returns the id that the database chose.
pub fn add_contact(conn: &Connection, name: &str, phone: Option<&str>) -> Result<i64> {
    let _ = conn;
    todo!("insert {name} with phone {phone:?}")
}

/// Returns the contact with this name. `Ok(None)` means there is none.
pub fn find_contact(conn: &Connection, name: &str) -> Result<Option<Contact>> {
    let _ = conn;
    todo!("look for {name}")
}

/// Returns all contacts, sorted by name.
pub fn list_contacts(conn: &Connection) -> Result<Vec<Contact>> {
    let _ = conn;
    todo!("read all contacts")
}
