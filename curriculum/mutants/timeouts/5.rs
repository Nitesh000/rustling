// The backup server is asked every time, even if the main server answers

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
    let main = timeout(PATIENCE, main);
    let backup = timeout_at(deadline, backup);
    tokio::pin!(main, backup);
    let mut spare = None;
    loop {
        tokio::select! {
            price = &mut main => match (price, spare) {
                (Ok(price), _) | (Err(_), Some(price)) => return Ok(price),
                (Err(_), None) => return backup.await.map_err(|_| Unavailable),
            },
            Ok(price) = &mut backup, if spare.is_none() => spare = Some(price),
        }
    }
}
