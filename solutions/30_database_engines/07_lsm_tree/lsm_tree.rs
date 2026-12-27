// lsm_tree: Fast writes by sorting later (one possible solution)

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
        self.memtable.insert(key.to_string(), value);
        if self.memtable.len() >= self.limit {
            // A BTreeMap gives its entries in order, so the run is sorted.
            let run = std::mem::take(&mut self.memtable).into_iter().collect();
            self.runs.insert(0, run);
        }
    }

    /// Uses a binary search in each run.
    pub fn get(&self, key: &str) -> Option<&str> {
        // A tombstone is a hit. Going on to older runs after it would bring
        // the removed value back.
        if let Some(hit) = self.memtable.get(key) {
            return hit.as_deref();
        }
        for run in &self.runs {
            if let Ok(i) = run.binary_search_by(|(k, _)| k.as_str().cmp(key)) {
                return run[i].1.as_deref();
            }
        }
        None
    }

    /// Returns all keys with `from <= key < to` and their values, sorted.
    pub fn scan(&self, from: &str, to: &str) -> Vec<(String, String)> {
        // From old to new, so that newer entries replace older ones. A real
        // engine walks through all runs at once and needs less memory.
        let mut merged = BTreeMap::new();
        for run in self.runs.iter().rev() {
            let start = run.partition_point(|(k, _)| k.as_str() < from);
            merged.extend(run[start..].iter().take_while(|(k, _)| k.as_str() < to).map(|(k, v)| (k, v)));
        }
        // Not `memtable.range(from..to)`: it panics if `from` is after `to`.
        merged.extend(self.memtable.iter().filter(|(k, _)| (from..to).contains(&k.as_str())));
        // The tombstones have done their work.
        merged.into_iter().filter_map(|(k, v)| Some((k.clone(), v.clone()?))).collect()
    }

    /// Merges the `count` newest runs into one, or all if there are fewer. If
    /// nothing remains of them, there is no run in their place.
    pub fn compact(&mut self, count: usize) {
        let count = count.min(self.runs.len());
        let merged: BTreeMap<_, _> = self.runs.drain(..count).rev().flatten().collect();
        let mut run: Run = merged.into_iter().collect();
        if self.runs.is_empty() {
            // Nothing older is left that a tombstone would have to hide. The
            // memtable doesn't matter, because it is newer.
            run.retain(|(_, value)| value.is_some());
        }
        if !run.is_empty() {
            self.runs.insert(0, run);
        }
    }
}
