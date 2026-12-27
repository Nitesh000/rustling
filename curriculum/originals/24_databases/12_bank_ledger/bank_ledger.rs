// bank_ledger: Project: money that never gets lost
//
// Banks don't store "balance = 100" and overwrite it. They keep a ledger: a
// list of entries that only grows. Every transfer writes two entries, minus
// for one account and plus for another. So the sum of all entries is always 0,
// and the balance of an account is the sum of its entries.
//
// Two things make this hard in practice:
//
// - Requests are repeated. A phone sends a payment, loses the network, and
//   sends it again. So each payment carries an idempotency key: a unique text.
//   The same key a second time returns the first result and moves nothing.
// - Requests overlap. "Is there enough money?" and "take it" must happen in
//   one transaction that has the write lock from the start. In SQLite this is
//   `conn.transaction_with_behavior(TransactionBehavior::Immediate)`. A normal
//   transaction asks for the lock at its first write. If somebody else wrote
//   after your first read, it fails with "database is locked".
//
// YOUR TASK: write `transfer`, `balance` and `statement`. The rules are in
// their comments. Triggers in the schema refuse to change old entries.
//
// Check it:  cargo run -- check bank_ledger
// Stuck?     cargo run -- hint bank_ledger

use std::path::Path;

use rusqlite::{Connection, Result as SqlResult};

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
        todo!("{key}: move {cents} from {from} to {to}")
    }

    /// Returns the balance in cents. A new account has 0.
    pub fn balance(&self, account: &str) -> Result<i64, LedgerError> {
        todo!("balance of {account}")
    }

    /// Returns the account's entries, oldest first: the key of the transfer,
    /// the amount (negative if money left), and the balance after it.
    pub fn statement(&self, account: &str) -> Result<Vec<(String, i64, i64)>, LedgerError> {
        todo!("statement of {account}")
    }
}
