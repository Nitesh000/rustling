//! The links in a SQLite database.

use rusqlite::Connection;
use std::path::Path;

/// AUTOINCREMENT: an id is never used again, also not after a row was deleted.
const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS links (
        id         INTEGER PRIMARY KEY AUTOINCREMENT,
        code       TEXT UNIQUE,
        url        TEXT NOT NULL,
        expires_at INTEGER,
        hits       INTEGER NOT NULL DEFAULT 0
    )";

#[derive(Debug, PartialEq)]
pub struct Link {
    pub code: String,
    pub url: String,
    pub hits: i64,
}

#[derive(Debug, PartialEq)]
pub enum StoreError {
    NotFound,
    Expired,
    AliasTaken,
    Database(rusqlite::Error),
}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError::Database(e)
    }
}

pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens the file and creates the table if it is not there yet.
    /// The path ":memory:" gives a database in memory.
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        todo!("open {path:?} and run {SCHEMA}")
    }

    /// Saves a link and returns its code: the alias, or else `code_for(id)`.
    /// It can happen that somebody has chosen this very code as an alias. Then
    /// take the next id, the visitor must not see an error.
    pub fn create(
        &mut self,
        url: &str,
        alias: Option<&str>,
        expires_at: Option<i64>,
    ) -> Result<String, StoreError> {
        todo!(
            "save {url} as {alias:?} until {expires_at:?}, connection: {:?}",
            self.conn
        )
    }

    /// Looks a link up. From the second `expires_at` on it is expired.
    pub fn find(&self, code: &str, now: i64) -> Result<Link, StoreError> {
        todo!("find {code} at {now} in {:?}", self.conn)
    }

    /// Like `find`, but counts a hit and returns the address.
    pub fn visit(&mut self, code: &str, now: i64) -> Result<String, StoreError> {
        todo!("visit {code} at {now}")
    }
}
