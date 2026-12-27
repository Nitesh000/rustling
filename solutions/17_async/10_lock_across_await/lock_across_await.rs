// lock_across_await: Don't fall asleep with the key (one possible solution)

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
        // The guard is a temporary of this statement and is gone at the semicolon.
        let known = self.known.lock().unwrap().get(currency).copied();
        if let Some(rate) = known {
            return rate;
        }

        // Nobody holds the lock while we wait for the network.
        let rate = self.source.fetch(currency).await;
        self.known.lock().unwrap().insert(currency.to_string(), rate);
        rate
        // The std mutex stays. It is held for a very short time and never during
        // an `.await`, and then it is the better choice in async code, too.
    }

    /// Loads a rate in the background, so that it is there when we need it.
    pub fn preload(self: Arc<Self>, currency: String) -> JoinHandle<u32> {
        tokio::spawn(async move { self.get(&currency).await })
    }
}
