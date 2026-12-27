// bank_ledger: Project: money that never gets lost (one possible solution)

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Result as SqlResult, TransactionBehavior};

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS accounts (
        name          TEXT PRIMARY KEY,
        may_overdraw  BOOLEAN NOT NULL    -- true for the outside world
    );
    CREATE TABLE IF NOT EXISTS transfers (
        id       INTEGER PRIMARY KEY,
        key      TEXT NOT NULL UNIQUE,    -- the idempotency key
        sender   TEXT NOT NULL,
        receiver TEXT NOT NULL,
        cents    INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS entries (
        id          INTEGER PRIMARY KEY,
        transfer_id INTEGER NOT NULL,
        account     TEXT NOT NULL,
        cents       INTEGER NOT NULL
    );
    CREATE INDEX IF NOT EXISTS entries_by_account ON entries (account);
    CREATE TRIGGER IF NOT EXISTS entries_stay BEFORE UPDATE ON entries
        BEGIN SELECT RAISE(ABORT, 'entries never change'); END;
    CREATE TRIGGER IF NOT EXISTS entries_remain BEFORE DELETE ON entries
        BEGIN SELECT RAISE(ABORT, 'entries are never deleted'); END;";

#[derive(Debug, PartialEq)]
pub enum LedgerError {
    /// Zero or negative.
    InvalidAmount,
    SameAccount,
    UnknownAccount(String),
    InsufficientFunds { available: i64 },
    /// The key belongs to a transfer with other accounts or another amount.
    KeyReused,
    Database(rusqlite::Error),
}

impl From<rusqlite::Error> for LedgerError {
    fn from(e: rusqlite::Error) -> Self {
        LedgerError::Database(e)
    }
}

pub struct Ledger {
    conn: Connection,
}

// These helpers take a `&Connection`. A transaction can be used as one, so
// they work inside and outside of transactions.
fn may_overdraw(conn: &Connection, account: &str) -> Result<bool, LedgerError> {
    conn.query_row("SELECT may_overdraw FROM accounts WHERE name = ?1", [account], |r| r.get(0))
        .optional()?
        .ok_or_else(|| LedgerError::UnknownAccount(account.to_string()))
}

fn sum(conn: &Connection, account: &str) -> SqlResult<i64> {
    // The sum of no rows is NULL, and coalesce makes it 0.
    conn.query_row("SELECT coalesce(sum(cents), 0) FROM entries WHERE account = ?1", [account], |r| r.get(0))
}

impl Ledger {
    /// Opens the file, or creates it. Each thread opens its own `Ledger`.
    pub fn open(path: &Path) -> SqlResult<Ledger> {
        let conn = Connection::open(path)?;
        // Wait for other writers instead of failing at once.
        conn.busy_timeout(std::time::Duration::from_secs(20))?;
        conn.execute_batch(SCHEMA)?;
        Ok(Ledger { conn })
    }

    pub fn add_account(&self, name: &str, may_overdraw: bool) -> SqlResult<()> {
        self.conn.execute("INSERT INTO accounts VALUES (?1, ?2)", (name, may_overdraw))?;
        Ok(())
    }

    /// Moves money and returns the id of the transfer. Checks in this order:
    ///
    /// 1. the amount is positive, and the accounts are different
    /// 2. the key: known with the same data returns the old id, known with
    ///    other data is `KeyReused`
    /// 3. both accounts exist (`from` first)
    /// 4. the balance of `from` is large enough, unless it may overdraw
    ///
    /// A failed transfer leaves nothing behind. Its key can be used again.
    pub fn transfer(&mut self, key: &str, from: &str, to: &str, cents: i64) -> Result<i64, LedgerError> {
        // A negative amount would steal money from the receiver.
        if cents <= 0 {
            return Err(LedgerError::InvalidAmount);
        }
        if from == to {
            return Err(LedgerError::SameAccount);
        }

        // The lock comes before the first read. Nothing that we check below
        // can change before we commit.
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let known = tx
            .query_row("SELECT id, sender, receiver, cents FROM transfers WHERE key = ?1", [key], |r| {
                Ok((r.get::<_, i64>(0)?, (r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?)))
            })
            .optional()?;
        if let Some((id, (sender, receiver, amount))) = known {
            let same = (sender.as_str(), receiver.as_str(), amount) == (from, to, cents);
            return if same { Ok(id) } else { Err(LedgerError::KeyReused) };
        }

        let overdraw = may_overdraw(&tx, from)?;
        may_overdraw(&tx, to)?; // only asks whether the account exists
        let available = sum(&tx, from)?;
        if !overdraw && available < cents {
            return Err(LedgerError::InsufficientFunds { available });
        }

        tx.execute(
            "INSERT INTO transfers (key, sender, receiver, cents) VALUES (?1, ?2, ?3, ?4)",
            (key, from, to, cents),
        )?;
        let id = tx.last_insert_rowid();
        for (account, amount) in [(from, -cents), (to, cents)] {
            tx.execute(
                "INSERT INTO entries (transfer_id, account, cents) VALUES (?1, ?2, ?3)",
                (id, account, amount),
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    /// Returns the balance in cents. A new account has 0.
    pub fn balance(&self, account: &str) -> Result<i64, LedgerError> {
        may_overdraw(&self.conn, account)?;
        Ok(sum(&self.conn, account)?)
    }

    /// Returns the account's entries, oldest first: the key of the transfer,
    /// the amount (negative if money left), and the balance after it.
    pub fn statement(&self, account: &str) -> Result<Vec<(String, i64, i64)>, LedgerError> {
        may_overdraw(&self.conn, account)?;
        // A window function adds up all rows until the current one.
        let mut stmt = self.conn.prepare(
            "SELECT t.key, e.cents, sum(e.cents) OVER (ORDER BY e.id)
            FROM entries e JOIN transfers t ON t.id = e.transfer_id
            WHERE e.account = ?1 ORDER BY e.id",
        )?;
        let rows = stmt.query_map([account], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<SqlResult<_>>()?;
        Ok(rows)
    }
}
