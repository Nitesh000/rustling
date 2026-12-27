// Even a fast answer is only returned after 200 ms

use std::future::Future;
use std::time::Duration;

use tokio::time::{Instant, timeout, timeout_at};

/// So long we wait for the main server.
pub const PATIENCE: Duration = Duration::from_millis(200);
/// So long we wait for everything together.
pub const TOTAL: Duration = Duration::from_millis(500);

#[derive(Debug, PartialEq, Eq)]
pub struct Unavailable;

/// Asks the main server for a price. If it has no answer after `PATIENCE`, asks the
/// backup server instead. Gives up when `TOTAL` has passed since the start.
///
/// The backup server is expensive, so it isn't asked without need.
pub async fn fetch_price(
    main: impl Future<Output = u32>,
    backup: impl Future<Output = u32>,
) -> Result<u32, Unavailable> {
    let deadline = Instant::now() + TOTAL;
    if let Ok(price) = timeout(PATIENCE, main).await {
        tokio::time::sleep_until(deadline - TOTAL + PATIENCE).await;
        return Ok(price);
    }
    timeout_at(deadline, backup).await.map_err(|_| Unavailable)
}
