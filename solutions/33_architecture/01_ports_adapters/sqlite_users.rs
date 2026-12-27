// The adapter: SQL and the errors of rusqlite stay in this file.

use crate::{StoreError, User, Users};
use rusqlite::{Connection, Error, OptionalExtension, ffi, params};

pub struct SqliteUsers {
    db: Connection,
}

impl SqliteUsers {
    pub fn new(db: Connection) -> rusqlite::Result<Self> {
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS users (
                email TEXT NOT NULL UNIQUE,
                name  TEXT NOT NULL CHECK (name <> '')
            )",
        )?;
        Ok(SqliteUsers { db })
    }
}

impl Users for SqliteUsers {
    fn add(&mut self, user: &User) -> Result<(), StoreError> {
        self.db
            .execute("INSERT INTO users (email, name) VALUES (?1, ?2)", params![user.email, user.name])
            .map(|_| ())
            .map_err(to_store_error)
    }

    fn find(&self, email: &str) -> Result<Option<User>, StoreError> {
        self.db
            .query_row("SELECT email, name FROM users WHERE email = ?1", [email], |row| {
                Ok(User { email: row.get(0)?, name: row.get(1)? })
            })
            // "No rows" is a normal answer, not an error.
            .optional()
            .map_err(to_store_error)
    }
}

/// Translates from the language of SQLite into the language of the core.
fn to_store_error(error: Error) -> StoreError {
    match error {
        // The extended code tells UNIQUE apart from CHECK and NOT NULL.
        Error::SqliteFailure(e, _) if e.extended_code == ffi::SQLITE_CONSTRAINT_UNIQUE => StoreError::EmailTaken,
        other => StoreError::Other(other.to_string()),
    }
}
