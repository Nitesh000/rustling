// memory_ordering: What the other thread sees
//
// The compiler and the processor may change the order of memory accesses, as
// long as ONE thread can't notice. Another thread can. The `Ordering` of an
// atomic access says what is promised:
//
//   Relaxed   This one value is never torn or lost. Nothing else.
//   Release   (for a store) Everything I did before is finished ...
//   Acquire   (for a load)  ... for whoever sees that stored value.
//
// On many computers such bugs show up once in a million runs. So we use `loom`:
// its atomics look like those of `std`, but `loom::model` tries out every order
// that the rules allow.
//
// YOUR TASK: one thread publishes a price, another one reads it. Sometimes the
// reader gets a price that is only half there. Find out why, and repair it with
// the weakest orderings that are enough.
//
// Check it:  cargo run -- check memory_ordering
// Stuck?     cargo run -- hint memory_ordering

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
        self.ready.store(true, Ordering::Relaxed);
    }

    /// The price as (euros, cents), or `None` if there is none yet.
    pub fn read(&self) -> Option<(u32, u32)> {
        let euros = self.euros.load(Ordering::Relaxed);
        let cents = self.cents.load(Ordering::Relaxed);
        self.ready.load(Ordering::Relaxed).then_some((euros, cents))
    }
}
