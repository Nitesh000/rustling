// typed_cache: A cache for every source (project)
//
// Asking a database or another server is slow. A cache keeps the last answers.
// Memory is limited, so a full cache throws something away: the entry that has
// not been used for the longest time. This rule is called LRU, "least recently
// used", and nearly every cache at work uses it or something close to it.
//
//     let mut cache: Cache<_, 100> = Cache::new(Users { ... });
//     cache.get(&7)       // asks the source
//     cache.get(&7)       // the answer is in memory
//
// This project uses the whole chapter: `Source` has associated types with
// bounds, and the size of the cache is a const generic.
//
// YOUR TASK: write the methods of `Cache`. You may add fields and methods.
//
// Check it:  cargo run -- check typed_cache
// Stuck?     cargo run -- hint typed_cache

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
        let _ = (key, self.clock, &mut self.source);
        todo!("look into {} entries, then ask the source", self.entries.len())
    }

    /// Forgets one value, because it has changed. Returns true if it was there.
    pub fn forget(&mut self, key: &S::Key) -> bool {
        let _ = key;
        todo!()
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
        todo!("{} hits, {} misses", self.hits, self.misses)
    }

    /// Gives the source back.
    pub fn into_source(self) -> S {
        self.source
    }
}
