// raii_guards: Clean up, whatever happens (one possible solution)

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
        // Not `let _ = ...`: that would drop the guard before the job starts.
        let _busy = BusyGuard::new(&self.busy);
        job()
    }
}

struct BusyGuard<'a>(&'a Cell<usize>);

impl<'a> BusyGuard<'a> {
    // The only place that adds 1, so adding and subtracting can't be separated.
    fn new(busy: &'a Cell<usize>) -> Self {
        busy.set(busy.get() + 1);
        BusyGuard(busy)
    }
}

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

/// The balance of every account.
pub type Accounts = HashMap<String, u64>;

pub struct Transaction<'a> {
    accounts: &'a mut Accounts,
    /// The old balance of every change, in order. `None`: it didn't exist.
    undo: Vec<(String, Option<u64>)>,
}

impl<'a> Transaction<'a> {
    pub fn begin(accounts: &'a mut Accounts) -> Self {
        Transaction { accounts, undo: Vec::new() }
    }

    pub fn balance(&self, name: &str) -> Option<u64> {
        self.accounts.get(name).copied()
    }

    pub fn set(&mut self, name: &str, balance: u64) {
        let old = self.accounts.insert(name.to_string(), balance);
        self.undo.push((name.to_string(), old));
    }

    /// Keeps the changes.
    pub fn commit(mut self) {
        // `drop` still runs at the end of this function, but finds nothing to undo.
        self.undo.clear();
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        // Backwards: if an account changed twice, its first value has to win.
        for (name, old) in self.undo.drain(..).rev() {
            match old {
                Some(balance) => self.accounts.insert(name, balance),
                None => self.accounts.remove(&name),
            };
        }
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
