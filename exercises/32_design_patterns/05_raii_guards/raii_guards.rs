// raii_guards: Clean up, whatever happens
//
// Code between "begin" and "end" can leave early: with `?`, with `return`, with
// a panic. Then "end" never runs. A guard does it in `Drop`, and `Drop` runs in
// all of these cases:
//
//     let _guard = begin();   // lives until the end of the block
//     work()?;                // whatever happens, `drop` runs
//
// One trap: `let _ = begin();` drops the guard at once. `_` alone keeps nothing.
//
// Here `pool.busy()` shows on a dashboard how many workers are busy. After a
// few days it says 40, although nobody works. And a transfer that failed in the
// middle has destroyed money.
//
// YOUR TASK: write the two guards and use them. A `Transaction` undoes all of
// its changes when it goes away without `commit`.
//
// Check it:  cargo run -- check raii_guards
// Stuck?     cargo run -- hint raii_guards

use std::cell::Cell;
use std::collections::HashMap;

#[derive(Default)]
pub struct Pool {
    busy: Cell<usize>,
}

impl Pool {
    pub fn busy(&self) -> usize {
        self.busy.get()
    }

    /// Runs a job. The worker counts as busy until the job is over.
    pub fn run<T, E>(&self, job: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
        self.busy.set(self.busy.get() + 1);
        let result = job()?;
        self.busy.set(self.busy.get() - 1);
        Ok(result)
    }
}

/// The balance of every account.
pub type Accounts = HashMap<String, u64>;

pub struct Transaction<'a> {
    accounts: &'a mut Accounts,
    // TODO: what does it need to undo the changes?
}

impl<'a> Transaction<'a> {
    pub fn begin(accounts: &'a mut Accounts) -> Self {
        Transaction { accounts }
    }

    pub fn balance(&self, name: &str) -> Option<u64> {
        self.accounts.get(name).copied()
    }

    pub fn set(&mut self, name: &str, balance: u64) {
        self.accounts.insert(name.to_string(), balance);
    }

    /// Keeps the changes.
    pub fn commit(self) {
        // TODO
    }
}

/// Moves money from one account to another.
pub fn transfer(accounts: &mut Accounts, from: &str, to: &str, amount: u64) -> Result<(), String> {
    let mut tx = Transaction::begin(accounts);
    let old = tx.balance(from).ok_or(format!("no account {from}"))?;
    tx.set(from, old.checked_sub(amount).ok_or("not enough money")?);
    let old = tx.balance(to).ok_or(format!("no account {to}"))?;
    tx.set(to, old + amount);
    tx.commit();
    Ok(())
}
