// atomics: Counting without a lock (one possible solution)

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
        // "Is there room?" and "take it" must be one step. With a separate `load`,
        // two threads could both see the last free place and both take it.
        self.active
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |active| {
                (active < self.limit).then_some(active + 1)
            })
            .ok()?;
        Some(self.next_id.fetch_add(1, Ordering::Relaxed))
    }

    /// Ends an upload of `bytes` bytes. Call it once for every successful `start`.
    pub fn finish(&self, bytes: u64) {
        self.largest.fetch_max(bytes, Ordering::Relaxed);
        self.active.fetch_sub(1, Ordering::Relaxed);
    }

    /// The size of the largest finished upload, or 0.
    pub fn largest(&self) -> u64 {
        self.largest.load(Ordering::Relaxed)
    }
}
