// The adapter: SQL and the errors of rusqlite stay in this file.

use crate::{StoreError, User, Users};
use rusqlite::Connection;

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
        // TODO: insert the user. When exactly is it `EmailTaken`? The table has
        // more than one rule that can be violated.
        let _ = &self.db;
        todo!("insert {user:?}")
    }

    fn find(&self, email: &str) -> Result<Option<User>, StoreError> {
        // TODO
        todo!("find {email}")
    }
}
