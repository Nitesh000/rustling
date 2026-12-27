// cancellation: Paid, but never shipped
//
// `JoinHandle::abort` stops a task at its next `.await`, wherever that is. The
// task gets no chance to finish what it has begun.
//
// The polite way is a request to stop. `CancellationToken` from the crate
// `tokio-util` is a flag that a task can wait for:
//
//     let stop = CancellationToken::new();
//     let stop2 = stop.clone();     // the same flag
//     stop.cancel();
//     stop2.cancelled().await;      // returns, because the flag is set
//
// The task decides when it looks at the flag: between two orders, but never in
// the middle of one.
//
// Whenever we install a new version of our shop, a few customers have paid and
// never get a parcel.
//
// YOUR TASK: change the worker so that `shutdown`
//   - lets the current order finish, and waits for that,
//   - starts no other order, even if the queue is full,
//   - returns immediately if the worker is waiting for an order.
//
// Check it:  cargo run -- check cancellation
// Stuck?     cargo run -- hint cancellation

pub mod shop;

use std::sync::Arc;

use shop::Shop;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

pub struct Worker {
    task: JoinHandle<()>,
}

impl Worker {
    /// Handles all orders from the queue, one after the other. Ends when the queue
    /// is closed or when `shutdown` is called.
    pub fn start(shop: Arc<Shop>, mut orders: mpsc::Receiver<u32>) -> Self {
        let task = tokio::spawn(async move {
            while let Some(order) = orders.recv().await {
                shop.charge(order).await;
                shop.ship(order).await;
            }
        });
        Self { task }
    }

    /// Stops the worker. When this returns, it has ended.
    pub async fn shutdown(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}
