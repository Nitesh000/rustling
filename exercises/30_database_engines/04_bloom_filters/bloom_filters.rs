// bloom_filters: "Certainly not" is a useful answer
//
// Before a database reads a file from the disk to look for a key, it asks a
// Bloom filter in memory. The filter says "certainly not here" or "maybe". It
// needs about 10 bits per key, whatever the size of the keys.
//
// It is a row of bits, all 0 at first. To insert a key, compute k positions
// from it and set those bits. A key can only be there if all its k bits are
// set. Sometimes other keys have set them all: a false positive. A false
// negative is impossible, and it must stay so.
//
// For n keys and a rate p of false positives, the best sizes are
//
//     bits = -n * ln(p) / ln(2)^2            k = bits / n * ln(2)
//
// You don't need k hash functions. Two numbers a and b from one hash give as
// many positions as you like: a, a + b, a + 2b, ... (each modulo `bits`).
//
// Filters are stored in files, so the hash must be the same tomorrow. The
// standard library's `RandomState` has a new secret in each run, and
// `DefaultHasher` may change with the next Rust version. `hash` is our own.
//
// YOUR TASK: write the five functions.
//
// Check it:  cargo run -- check bloom_filters
// Stuck?     cargo run -- hint bloom_filters

#[derive(Debug, Clone, PartialEq)]
pub struct BloomFilter {
    /// Number of positions per key.
    k: u32,
    /// 64 bits each.
    words: Vec<u64>,
}

/// Mixes the bytes into 128 bits. It never changes.
fn hash(key: &[u8]) -> (u64, u64) {
    let mix = |mut x: u64| {
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    };
    let fnv = key.iter().fold(0xcbf29ce484222325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    (mix(fnv), mix(fnv ^ 0x9e3779b97f4a7c15))
}

impl BloomFilter {
    /// A filter for `n` keys with a rate `p` of false positives, like 0.01.
    /// The number of bits is rounded up to a multiple of 64. There is at least
    /// one word, and k is at least 1.
    pub fn new(n: usize, p: f64) -> BloomFilter {
        todo!("sizes for {n} keys and a rate of {p}")
    }

    pub fn bits(&self) -> usize {
        self.words.len() * 64
    }

    pub fn k(&self) -> u32 {
        self.k
    }

    pub fn insert(&mut self, key: &[u8]) {
        todo!("set {} bits for {:?}", self.k, hash(key))
    }

    /// False means that the key was never inserted.
    pub fn may_contain(&self, key: &[u8]) -> bool {
        todo!("look at {} bits for {:?}", self.k, hash(key))
    }

    /// k as a u32, then all words, everything little endian.
    pub fn to_bytes(&self) -> Vec<u8> {
        todo!("write {self:?}")
    }

    /// The opposite of `to_bytes`. Returns `None` if the bytes can't be a
    /// filter: k is 0, there are no words, or the last word isn't complete.
    pub fn from_bytes(bytes: &[u8]) -> Option<BloomFilter> {
        todo!("read {bytes:?}")
    }
}
