// sharded_map: Many small locks
//
// A `Mutex<HashMap>` lets only one thread work at a time, even if all of them
// want different keys. The way out: split the map into several parts, called
// shards. Each has its own lock, and the hash of the key decides which shard is
// responsible:
//
//     shard number = hash(key) % number of shards
//
// The well-known crate `dashmap` works like this.
//
// YOUR TASK: this map has one big lock. Split it into `shards` parts. The
// public functions stay the same.
//
// Check it:  cargo run -- check sharded_map
// Stuck?     cargo run -- hint sharded_map

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard};

pub struct ShardedMap<K, V> {
    map: Mutex<HashMap<K, V>>,
}

impl<K: Hash + Eq, V: Default> ShardedMap<K, V> {
    /// # Panics
    /// If `shards` is 0.
    pub fn new(shards: usize) -> Self {
        assert!(shards > 0, "a map needs at least one shard");
        ShardedMap { map: Mutex::new(HashMap::new()) }
    }

    /// The part of the map that is responsible for this key.
    fn shard(&self, _key: &K) -> MutexGuard<'_, HashMap<K, V>> {
        self.map.lock().unwrap()
    }

    /// Changes the value of a key, which starts with `V::default()`. Nobody
    /// else can touch this key while `edit` runs.
    pub fn update<R>(&self, key: K, edit: impl FnOnce(&mut V) -> R) -> R {
        edit(self.shard(&key).entry(key).or_default())
    }

    pub fn get(&self, key: &K) -> Option<V>
    where
        V: Clone,
    {
        self.shard(key).get(key).cloned()
    }

    pub fn remove(&self, key: &K) -> Option<V> {
        self.shard(key).remove(key)
    }

    /// The number of keys. Other threads may change it at any time, so it is
    /// only a snapshot.
    pub fn len(&self) -> usize {
        self.map.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
