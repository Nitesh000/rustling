// cancellation: Paid, but never shipped (one possible solution)

pub mod shop;

use std::sync::Arc;

use shop::Shop;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

pub struct Worker {
    task: JoinHandle<()>,
    stop: CancellationToken,
}

impl Worker {
    /// Handles all orders from the queue, one after the other. Ends when the queue
    /// is closed or when `shutdown` is called.
    pub fn start(shop: Arc<Shop>, mut orders: mpsc::Receiver<u32>) -> Self {
        let stop = CancellationToken::new();
        let stopped = stop.clone();
        let task = tokio::spawn(async move {
            loop {
                // Only waiting for an order may be interrupted. `select!` drops the
                // future that loses, so charging and shipping don't belong in it.
                let order = tokio::select! {
                    // Without `biased`, `select!` picks at random if both are ready,
                    // and could start another order after the shutdown.
                    biased;
                    _ = stopped.cancelled() => break,
                    order = orders.recv() => order,
                };
                let Some(order) = order else { break };
                shop.charge(order).await;
                shop.ship(order).await;
            }
        });
        Self { task, stop }
    }

    /// Stops the worker. When this returns, it has ended.
    pub async fn shutdown(self) {
        self.stop.cancel();
        // A panic of the worker belongs in the logs of a real program.
        let _ = self.task.await;
    }
}
