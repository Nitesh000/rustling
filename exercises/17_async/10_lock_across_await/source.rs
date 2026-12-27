//! A slow web service with exchange rates. You don't need to change it.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::time::sleep;

#[derive(Default)]
pub struct Source {
    requests: AtomicUsize,
}

impl Source {
    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::Relaxed)
    }

    /// The rate in cents. Needs 100 ms.
    pub async fn fetch(&self, currency: &str) -> u32 {
        self.requests.fetch_add(1, Ordering::Relaxed);
        sleep(Duration::from_millis(100)).await;
        currency.bytes().map(u32::from).sum()
    }
}
