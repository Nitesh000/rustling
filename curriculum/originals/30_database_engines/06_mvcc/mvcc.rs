// mvcc: Readers and writers that don't wait
//
// A report reads a million rows while others keep selling. Should they wait?
// PostgreSQL and many others say no, with multi-version concurrency control:
// a change never overwrites a value, it adds a new version with a time.
//
//     "price":  (time 1, 10)  (time 4, 12)  (time 9, removed)
//
// A transaction remembers the time when it began, and reads the newest
// version that isn't younger. So it sees a snapshot of the database: always
// the same, whatever others commit. Its own writes are kept aside, and only
// this transaction sees them. `commit` gives them a new time, all the same.
//
// If somebody else has committed a key since our begin, and we also changed
// it, we would silently undo that change. So the second one gets a `Conflict`,
// and nothing of it is stored. The usual reaction is to try again.
//
// Old versions pile up. `vacuum` removes those that no active transaction,
// and no future one, can see.
//
// YOUR TASK: write `get`, `commit` and `vacuum`.
//
// Check it:  cargo run -- check mvcc
// Stuck?     cargo run -- hint mvcc

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Debug, PartialEq)]
pub struct Conflict {
    pub key: String,
}

#[derive(Debug)]
struct Version {
    time: u64,
    /// `None`: the key was removed.
    value: Option<String>,
}

#[derive(Debug, Default)]
struct State {
    /// The time of the last commit.
    now: u64,
    /// The versions of each key, oldest first.
    data: BTreeMap<String, Vec<Version>>,
    /// The begin of each active transaction, and how many began then.
    active: BTreeMap<u64, usize>,
}

#[derive(Debug, Clone, Default)]
pub struct Db {
    state: Arc<Mutex<State>>,
}

pub struct Transaction {
    db: Db,
    begin: u64,
    writes: BTreeMap<String, Option<String>>,
}

impl Db {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    pub fn begin(&self) -> Transaction {
        let mut state = self.lock();
        let begin = state.now;
        *state.active.entry(begin).or_default() += 1;
        Transaction { db: self.clone(), begin, writes: BTreeMap::new() }
    }

    /// How many versions are stored, of all keys together.
    pub fn versions(&self) -> usize {
        self.lock().data.values().map(Vec::len).sum()
    }

    /// Removes all versions that nobody can see any more. A removed key
    /// disappears completely once nobody can see its last value.
    pub fn vacuum(&self) {
        todo!("clean {:?}", self.lock())
    }
}

impl Transaction {
    /// Returns the value from this transaction's own writes, or else from its
    /// snapshot.
    pub fn get(&self, key: &str) -> Option<String> {
        todo!("read {key} as it was at {}, own writes: {:?}", self.begin, self.writes)
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.writes.insert(key.to_string(), Some(value.to_string()));
    }

    pub fn remove(&mut self, key: &str) {
        self.writes.insert(key.to_string(), None);
    }

    /// Stores all writes, or none. The conflict names the first key in
    /// alphabetical order. Transactions that only read never fail.
    pub fn commit(self) -> Result<(), Conflict> {
        todo!("store {:?}", self.writes)
    }
}

/// Also runs at the end of `commit`. Without a commit, the writes are lost.
impl Drop for Transaction {
    fn drop(&mut self) {
        let mut state = self.db.lock();
        if let Some(count) = state.active.get_mut(&self.begin) {
            *count -= 1;
            if *count == 0 {
                state.active.remove(&self.begin);
            }
        }
    }
}
