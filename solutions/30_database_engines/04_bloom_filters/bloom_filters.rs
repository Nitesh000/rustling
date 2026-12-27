// bloom_filters: "Certainly not" is a useful answer (one possible solution)

use std::f64::consts::LN_2;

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
        let n = n.max(1) as f64; // no division by zero
        let bits = -n * p.ln() / (LN_2 * LN_2);
        let words = ((bits / 64.0).ceil() as usize).max(1);
        let k = ((bits / n * LN_2).round() as u32).max(1);
        BloomFilter { k, words: vec![0; words] }
    }

    pub fn bits(&self) -> usize {
        self.words.len() * 64
    }

    pub fn k(&self) -> u32 {
        self.k
    }

    /// The word and the mask for each position of a key. `insert` and
    /// `may_contain` share this, so they can never disagree.
    fn positions(&self, key: &[u8]) -> impl Iterator<Item = (usize, u64)> + use<> {
        let (a, b) = hash(key);
        // An odd step. With b = 0, all positions would be the same.
        let b = b | 1;
        let bits = self.bits() as u64;
        (0..u64::from(self.k)).map(move |i| {
            let bit = a.wrapping_add(i.wrapping_mul(b)) % bits;
            ((bit / 64) as usize, 1 << (bit % 64))
        })
    }

    pub fn insert(&mut self, key: &[u8]) {
        for (word, mask) in self.positions(key) {
            self.words[word] |= mask;
        }
    }

    /// False means that the key was never inserted.
    pub fn may_contain(&self, key: &[u8]) -> bool {
        self.positions(key).all(|(word, mask)| self.words[word] & mask != 0)
    }

    /// k as a u32, then all words, everything little endian.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = self.k.to_le_bytes().to_vec();
        out.extend(self.words.iter().flat_map(|w| w.to_le_bytes()));
        out
    }

    /// The opposite of `to_bytes`. Returns `None` if the bytes can't be a
    /// filter: k is 0, there are no words, or the last word isn't complete.
    pub fn from_bytes(bytes: &[u8]) -> Option<BloomFilter> {
        let (k, rest) = bytes.split_first_chunk()?;
        let (words, incomplete) = rest.as_chunks();
        let k = u32::from_le_bytes(*k);
        if k == 0 || words.is_empty() || !incomplete.is_empty() {
            return None;
        }
        Some(BloomFilter { k, words: words.iter().map(|w| u64::from_le_bytes(*w)).collect() })
    }
}
