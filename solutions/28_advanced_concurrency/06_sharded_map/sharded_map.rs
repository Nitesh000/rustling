// sharded_map: Many small locks (one possible solution)

use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, RandomState};
use std::sync::{Mutex, MutexGuard};

pub struct ShardedMap<K, V> {
    shards: Vec<Mutex<HashMap<K, V>>>,
    // Stored, because every `RandomState::new()` hashes differently. With a new
    // one per call we would look for a key in the wrong shard.
    hasher: RandomState,
}

impl<K: Hash + Eq, V: Default> ShardedMap<K, V> {
    /// # Panics
    /// If `shards` is 0.
    pub fn new(shards: usize) -> Self {
        assert!(shards > 0, "a map needs at least one shard");
        ShardedMap {
            shards: std::iter::repeat_with(Mutex::default).take(shards).collect(),
            hasher: RandomState::new(),
        }
    }

    /// The part of the map that is responsible for this key.
    fn shard(&self, key: &K) -> MutexGuard<'_, HashMap<K, V>> {
        let number = self.hasher.hash_one(key) % self.shards.len() as u64;
        self.shards[number as usize].lock().unwrap()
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
        // One lock after the other, never two at once: no deadlock is possible.
        self.shards.iter().map(|shard| shard.lock().unwrap().len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
