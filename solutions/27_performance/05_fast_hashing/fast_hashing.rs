// fast_hashing: A hash function of your own (one possible solution)

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hash, Hasher};

const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0100_0000_01b3;

pub struct Fnv1a(u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Fnv1a(OFFSET)
    }
}

impl Hasher for Fnv1a {
    /// Can be called several times for one key: the parts belong together.
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= u64::from(byte);
            // The product is meant to overflow. A plain `*` panics in debug builds.
            self.0 = self.0.wrapping_mul(PRIME);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// A `HashMap` with our hash function. Create one with `FastMap::default()`.
pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv1a>>;

/// How often does each key occur?
pub fn tally<K: Hash + Eq>(keys: &[K]) -> FastMap<&K, u32> {
    // With enough room from the start the map never grows, so it never has to
    // hash its keys again to move them.
    let mut counts = FastMap::with_capacity_and_hasher(keys.len(), Default::default());
    for key in keys {
        // `entry` looks the place up once and keeps it.
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}
