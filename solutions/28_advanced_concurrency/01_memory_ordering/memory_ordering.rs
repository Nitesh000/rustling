// memory_ordering: What the other thread sees (one possible solution)

use loom::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub struct Ticker {
    euros: AtomicU32,
    cents: AtomicU32,
    ready: AtomicBool,
}

impl Ticker {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Ticker { euros: AtomicU32::new(0), cents: AtomicU32::new(0), ready: AtomicBool::new(false) }
    }

    /// Announces the price. Called only once.
    pub fn publish(&self, euros: u32, cents: u32) {
        self.euros.store(euros, Ordering::Relaxed);
        self.cents.store(cents, Ordering::Relaxed);
        // Release: the two stores above are finished for whoever sees `true`.
        self.ready.store(true, Ordering::Release);
    }

    /// The price as (euros, cents), or `None` if there is none yet.
    pub fn read(&self) -> Option<(u32, u32)> {
        // The flag first. Acquire is the other half of the Release: later loads
        // see everything that happened before the flag was set.
        if !self.ready.load(Ordering::Acquire) {
            return None;
        }
        // The flag protects the values, so Relaxed is enough here.
        Some((self.euros.load(Ordering::Relaxed), self.cents.load(Ordering::Relaxed)))
    }
}
