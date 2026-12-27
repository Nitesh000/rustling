// typed_cache: A cache for every source (one possible solution)

use std::collections::HashMap;
use std::hash::Hash;

/// Something slow that can be asked for values.
pub trait Source {
    type Key: Eq + Hash + Clone;
    type Value;

    /// Returns `None` if there is no value for this key.
    fn load(&mut self, key: &Self::Key) -> Option<Self::Value>;
}

struct Entry<V> {
    value: V,
    /// The time of the last use. Our clock counts the uses.
    last_used: u64,
}

/// Remembers up to `SIZE` values of a source.
pub struct Cache<S: Source, const SIZE: usize> {
    source: S,
    entries: HashMap<S::Key, Entry<S::Value>>,
    clock: u64,
    hits: u64,
    misses: u64,
}

impl<S: Source, const SIZE: usize> Cache<S, SIZE> {
    pub fn new(source: S) -> Self {
        // A cache for 0 values makes no sense. This line is checked while
        // compiling, so nobody can get it wrong.
        const { assert!(SIZE > 0, "a cache needs room for at least one value") };
        Cache { source, entries: HashMap::new(), clock: 0, hits: 0, misses: 0 }
    }

    /// Returns the value from memory (a hit), or asks the source (a miss) and
    /// remembers the answer. If the cache is full, the least recently used
    /// entry makes room. "There is no value" is not remembered, and nothing is
    /// thrown away for it.
    pub fn get(&mut self, key: &S::Key) -> Option<&S::Value> {
        // First make sure that the entry is there, then borrow it once at the
        // end. Returning a borrow from the middle of the function would keep
        // `self` borrowed, and the borrow checker would refuse the rest.
        if self.entries.contains_key(key) {
            self.hits += 1;
        } else {
            self.misses += 1;
            // Load before making room: `?` leaves here if there is no value.
            let value = self.source.load(key)?;
            if self.entries.len() >= SIZE {
                self.remove_oldest();
            }
            self.entries.insert(key.clone(), Entry { value, last_used: 0 });
        }

        self.clock += 1;
        let entry = self.entries.get_mut(key)?;
        entry.last_used = self.clock;
        Some(&entry.value)
    }

    /// Looks at every entry. That is fine for a small cache. Big ones also keep
    /// a linked list in the order of use.
    fn remove_oldest(&mut self) {
        let mut oldest: Option<(&S::Key, u64)> = None;
        for (key, entry) in &self.entries {
            if oldest.is_none_or(|(_, time)| entry.last_used < time) {
                oldest = Some((key, entry.last_used));
            }
        }
        // The clone ends the borrow of `entries`, so that we can change it.
        if let Some((key, _)) = oldest {
            let key = key.clone();
            self.entries.remove(&key);
        }
    }

    /// Forgets one value, because it has changed. Returns true if it was there.
    pub fn forget(&mut self, key: &S::Key) -> bool {
        self.entries.remove(key).is_some()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// How many calls of `get` were answered from memory, from 0.0 to 1.0. It
    /// is 0.0 if there were no calls.
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            return 0.0;
        }
        self.hits as f64 / total as f64
    }

    /// Gives the source back.
    pub fn into_source(self) -> S {
        self.source
    }
}
