// lock_across_await: Don't fall asleep with the key
//
// A task can pause at every `.await` and may continue on another thread. The
// guard of a `std::sync::Mutex` must stay on its thread. So a task that holds one
// during an `.await` can't be spawned, and the compiler says:
//
//     future cannot be sent between threads safely
//
// Many people now change to `tokio::sync::Mutex`, whose guard may travel. Then it
// compiles, but look at what it does: the lock is held while the task waits for
// the network, and everybody else waits with it.
//
// YOUR TASK: make it compile AND fast. Ten tasks that ask for ten new currencies
// need 100 ms together. If two tasks ask for the same new currency at the same
// moment, it is fine to fetch it twice.
//
// Check it:  cargo run -- check lock_across_await
// Stuck?     cargo run -- hint lock_across_await

pub mod source;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use source::Source;
use tokio::task::JoinHandle;

#[derive(Default)]
pub struct Rates {
    known: Mutex<HashMap<String, u32>>,
    pub source: Source,
}

impl Rates {
    /// Returns the rate of a currency, and remembers it.
    pub async fn get(&self, currency: &str) -> u32 {
        let mut known = self.known.lock().unwrap();
        if let Some(rate) = known.get(currency) {
            return *rate;
        }
        let rate = self.source.fetch(currency).await;
        known.insert(currency.to_string(), rate);
        rate
    }

    /// Loads a rate in the background, so that it is there when we need it.
    pub fn preload(self: Arc<Self>, currency: String) -> JoinHandle<u32> {
        tokio::spawn(async move { self.get(&currency).await })
    }
}
