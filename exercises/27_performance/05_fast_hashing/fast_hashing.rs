// fast_hashing: A hash function of your own
//
// `HashMap` normally uses SipHash. It is safe against attackers who send keys
// that all land in the same place, but it is not the fastest. For keys that
// you create yourself (ids, words of a source file) a simpler hash is fine.
// In real projects take the crate `rustc-hash` or `ahash`. Here you build
// FNV-1a, which is short enough to understand completely:
//
//     hash = 0xcbf29ce484222325
//     for every byte:  hash = hash XOR byte, then hash = hash * 0x100000001b3
//                      (only the lowest 64 bits of the product are kept)
//
// Never use such a hash for keys that strangers can choose.
//
// YOUR TASK:
//   1. Write the hasher.
//   2. `tally` hashes each key up to three times, and again whenever the map
//      grows. Make it hash every key exactly once.
//
// Check it:  cargo run -- check fast_hashing
// Stuck?     cargo run -- hint fast_hashing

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
        // TODO
        todo!("mix {} bytes into {:x} with {PRIME:x}", bytes.len(), self.0)
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// A `HashMap` with our hash function. Create one with `FastMap::default()`.
pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv1a>>;

/// How often does each key occur?
pub fn tally<K: Hash + Eq>(keys: &[K]) -> FastMap<&K, u32> {
    let mut counts = FastMap::default();
    for key in keys {
        if counts.contains_key(key) {
            let old = counts[key];
            counts.insert(key, old + 1);
        } else {
            counts.insert(key, 1);
        }
    }
    counts
}
