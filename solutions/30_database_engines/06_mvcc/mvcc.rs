// mvcc: Readers and writers that don't wait (one possible solution)
//
// Even this has a gap, called write skew: two transactions read the same rows
// and then change different ones. Each alone would be fine, but not both. For
// such rules, databases offer the stricter level "serializable".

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
        let mut state = self.lock();
        // Nobody reads at an earlier time than this, now or later.
        let horizon = state.active.first_key_value().map_or(state.now, |(&begin, _)| begin);
        state.data.retain(|_, versions| {
            // Of the versions up to the horizon, only the last one is visible.
            let visible = versions.partition_point(|v| v.time <= horizon);
            versions.drain(..visible.saturating_sub(1));
            // A tombstone at the start says the same as no version at all.
            if versions.first().is_some_and(|v| v.time <= horizon && v.value.is_none()) {
                versions.remove(0);
            }
            !versions.is_empty()
        });
    }
}

impl Transaction {
    /// Returns the value from this transaction's own writes, or else from its
    /// snapshot.
    pub fn get(&self, key: &str) -> Option<String> {
        // An own `None` is an answer too: we have removed the key.
        if let Some(own) = self.writes.get(key) {
            return own.clone();
        }
        let state = self.db.lock();
        let versions = state.data.get(key)?;
        versions.iter().rev().find(|v| v.time <= self.begin)?.value.clone()
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.writes.insert(key.to_string(), Some(value.to_string()));
    }

    pub fn remove(&mut self, key: &str) {
        self.writes.insert(key.to_string(), None);
    }

    /// Stores all writes, or none. The conflict names the first key in
    /// alphabetical order. Transactions that only read never fail.
    pub fn commit(mut self) -> Result<(), Conflict> {
        let writes = std::mem::take(&mut self.writes);
        if writes.is_empty() {
            return Ok(());
        }
        // One lock for checking and storing. The guard is a local variable, so
        // it is dropped before `self`, whose `drop` needs the lock again.
        let mut state = self.db.lock();
        // Check everything first, so that a conflict leaves nothing behind.
        for key in writes.keys() {
            let last = state.data.get(key).and_then(|versions| versions.last());
            if last.is_some_and(|v| v.time > self.begin) {
                return Err(Conflict { key: key.clone() });
            }
        }
        state.now += 1;
        let time = state.now;
        for (key, value) in writes {
            state.data.entry(key).or_default().push(Version { time, value });
        }
        Ok(())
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
