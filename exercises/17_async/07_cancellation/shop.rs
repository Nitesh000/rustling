//! The payment and shipping services of the shop. You don't need to change it.

use std::sync::Mutex;
use std::time::Duration;

use tokio::time::sleep;

#[derive(Default)]
pub struct Shop {
    log: Mutex<Vec<String>>,
}

impl Shop {
    /// Everything that has happened so far.
    pub fn log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    /// Takes the customer's money. Needs 100 ms.
    pub async fn charge(&self, order: u32) {
        sleep(Duration::from_millis(100)).await;
        self.log.lock().unwrap().push(format!("charged {order}"));
    }

    /// Sends the parcel. Needs 100 ms.
    pub async fn ship(&self, order: u32) {
        sleep(Duration::from_millis(100)).await;
        self.log.lock().unwrap().push(format!("shipped {order}"));
    }
}
