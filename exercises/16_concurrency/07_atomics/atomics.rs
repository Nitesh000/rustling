// atomics: Counting without a lock
//
// For a single number a mutex is more than you need. Atomic numbers can be
// changed by many threads through a shared reference:
//
//     let visits = AtomicU64::new(0);
//     visits.fetch_add(1, Ordering::Relaxed);     // returns the OLD value
//     visits.load(Ordering::Relaxed);             // 1
//
// The important part: `fetch_add` reads and writes in ONE step. If you `load`,
// calculate and `store`, another thread can write in between, and its change is
// lost. There is also `fetch_max`, and for everything else `try_update`: it
// runs your closure again if another thread was faster.
//
// `Ordering::Relaxed` is enough as long as the number stands for itself and
// doesn't announce that other data is ready.
//
// YOUR TASK: write the three methods. Every one of them must be correct when many
// threads call it at once. No mutex, please.
//
// Check it:  cargo run -- check atomics
// Stuck?     cargo run -- hint atomics

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Keeps count of the uploads of a server.
pub struct Uploads {
    limit: usize,
    active: AtomicUsize,
    next_id: AtomicU64,
    largest: AtomicU64,
}

impl Uploads {
    /// Allows `limit` uploads at the same time.
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            active: AtomicUsize::new(0),
            next_id: AtomicU64::new(1),
            largest: AtomicU64::new(0),
        }
    }

    /// Starts an upload and returns its number: 1, 2, 3 and so on. Returns `None`
    /// if `limit` uploads are active. `None` uses up no number.
    pub fn start(&self) -> Option<u64> {
        // TODO
        let _ = (&self.next_id, Ordering::Relaxed);
        todo!("start an upload if fewer than {} are active", self.limit)
    }

    /// Ends an upload of `bytes` bytes. Call it once for every successful `start`.
    pub fn finish(&self, bytes: u64) {
        // TODO
        todo!("one upload less than {:?}, and {bytes} may be a record", self.active)
    }

    /// The size of the largest finished upload, or 0.
    pub fn largest(&self) -> u64 {
        // TODO
        todo!("read {:?}", self.largest)
    }
}
