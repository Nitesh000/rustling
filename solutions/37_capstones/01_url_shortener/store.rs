//! The links in a SQLite database.

use crate::code::code_for;
use rusqlite::{Connection, ErrorCode, OptionalExtension, params};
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
        let conn = Connection::open(path)?;
        conn.execute(SCHEMA, [])?;
        Ok(Store { conn })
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
        const INSERT: &str = "INSERT INTO links (code, url, expires_at) VALUES (?1, ?2, ?3)";
        if let Some(alias) = alias {
            // No SELECT before it: another request could take the alias in
            // between. The UNIQUE rule of the database can't be fooled.
            return match self.conn.execute(INSERT, params![alias, url, expires_at]) {
                Err(e) if is_duplicate(&e) => Err(StoreError::AliasTaken),
                Err(e) => Err(e.into()),
                Ok(_) => Ok(alias.to_string()),
            };
        }
        let tx = self.conn.transaction()?;
        let code = loop {
            tx.execute(INSERT, params![None::<&str>, url, expires_at])?;
            let id = tx.last_insert_rowid();
            let code = code_for(id as u64);
            match tx.execute(
                "UPDATE links SET code = ?2 WHERE id = ?1",
                params![id, code],
            ) {
                Ok(_) => break code,
                Err(e) if is_duplicate(&e) => {
                    tx.execute("DELETE FROM links WHERE id = ?1", [id])?;
                }
                Err(e) => return Err(e.into()),
            }
        };
        tx.commit()?;
        Ok(code)
    }

    /// Looks a link up. From the second `expires_at` on it is expired.
    pub fn find(&self, code: &str, now: i64) -> Result<Link, StoreError> {
        let sql = "SELECT url, hits, expires_at FROM links WHERE code = ?1";
        let row = self.conn.query_row(sql, [code], |row| {
            let link = Link {
                code: code.to_string(),
                url: row.get(0)?,
                hits: row.get(1)?,
            };
            Ok((link, row.get::<_, Option<i64>>(2)?))
        });
        match row.optional()? {
            None => Err(StoreError::NotFound),
            Some((_, Some(end))) if now >= end => Err(StoreError::Expired),
            Some((link, _)) => Ok(link),
        }
    }

    /// Like `find`, but counts a hit and returns the address.
    pub fn visit(&mut self, code: &str, now: i64) -> Result<String, StoreError> {
        let link = self.find(code, now)?;
        // The database adds. "Read 5, write 6" loses hits if a second server
        // does the same at the same moment.
        self.conn
            .execute("UPDATE links SET hits = hits + 1 WHERE code = ?1", [code])?;
        Ok(link.url)
    }
}

fn is_duplicate(e: &rusqlite::Error) -> bool {
    matches!(e, rusqlite::Error::SqliteFailure(e, _) if e.code == ErrorCode::ConstraintViolation)
}
