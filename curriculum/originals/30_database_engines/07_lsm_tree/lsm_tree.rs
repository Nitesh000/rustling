// lsm_tree: Fast writes by sorting later
//
// RocksDB, Cassandra and many others store data in a log-structured merge
// tree. New data goes into a sorted table in memory, the memtable. When it is
// full, it is written to the disk as a sorted file, a run. Runs never change.
//
//     memtable   { b: 9 }                  newest
//     run 0      { a: 5, c: removed }
//     run 1      { a: 1, b: 2, c: 3 }      oldest
//
// To read a key, look into the memtable, then into the runs from new to old.
// The first hit counts. A removed key needs a tombstone, or the old value
// would come back to life.
//
// With many runs, reading gets slow, so runs are merged ("compaction"). For
// each key only the newest entry stays. When may a tombstone go too? Only if
// no older run is left that could still have the key.
//
// YOUR TASK: write `put`, `get`, `scan` and `compact`. Runs are vectors here,
// so that you can concentrate on the idea.
//
// Check it:  cargo run -- check lsm_tree
// Stuck?     cargo run -- hint lsm_tree

use std::collections::BTreeMap;

/// Sorted by key. `None` is a tombstone.
pub type Run = Vec<(String, Option<String>)>;

pub struct LsmTree {
    memtable: BTreeMap<String, Option<String>>,
    /// The memtable becomes a run when it has this many entries.
    limit: usize,
    /// Newest first.
    runs: Vec<Run>,
}

impl LsmTree {
    pub fn new(limit: usize) -> LsmTree {
        LsmTree { memtable: BTreeMap::new(), limit, runs: vec![] }
    }

    pub fn runs(&self) -> &[Run] {
        &self.runs
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.put(key, Some(value.to_string()));
    }

    pub fn remove(&mut self, key: &str) {
        self.put(key, None);
    }

    /// Stores an entry. A full memtable becomes the newest run.
    fn put(&mut self, key: &str, value: Option<String>) {
        todo!("store {key} = {value:?}, the limit is {}", self.limit)
    }

    /// Uses a binary search in each run.
    pub fn get(&self, key: &str) -> Option<&str> {
        todo!("look for {key} in {} entries and {} runs", self.memtable.len(), self.runs.len())
    }

    /// Returns all keys with `from <= key < to` and their values, sorted.
    pub fn scan(&self, from: &str, to: &str) -> Vec<(String, String)> {
        todo!("scan from {from} to {to}")
    }

    /// Merges the `count` newest runs into one, or all if there are fewer. If
    /// nothing remains of them, there is no run in their place.
    pub fn compact(&mut self, count: usize) {
        todo!("merge {count} runs")
    }
}
