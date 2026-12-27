// rusqlite_basics: A database in your program (one possible solution)

use rusqlite::{Connection, OptionalExtension, Result, Row, params};

#[derive(Debug, Clone, PartialEq)]
pub struct Contact {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
}

impl Contact {
    // One place knows the order of the columns.
    fn from_row(row: &Row) -> Result<Contact> {
        Ok(Contact { id: row.get(0)?, name: row.get(1)?, phone: row.get(2)? })
    }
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
    conn.execute("INSERT INTO contacts (name, phone) VALUES (?1, ?2)", params![name, phone])?;
    Ok(conn.last_insert_rowid())
}

/// Returns the contact with this name. `Ok(None)` means there is none.
pub fn find_contact(conn: &Connection, name: &str) -> Result<Option<Contact>> {
    // `optional` turns only "no rows" into None. `.ok()` would also hide a
    // missing table or a locked database.
    conn.query_row("SELECT id, name, phone FROM contacts WHERE name = ?1", [name], Contact::from_row)
        .optional()
}

/// Returns all contacts, sorted by name.
pub fn list_contacts(conn: &Connection) -> Result<Vec<Contact>> {
    let mut stmt = conn.prepare("SELECT id, name, phone FROM contacts ORDER BY name")?;
    // Every row can fail. Collecting into a Result stops at the first error.
    stmt.query_map([], Contact::from_row)?.collect()
}
