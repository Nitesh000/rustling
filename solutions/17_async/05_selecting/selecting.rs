// selecting: The batch that waits forever (one possible solution)

use std::time::Duration;

use tokio::sync::mpsc;
use tokio::time::{Instant, sleep_until};

/// Collects rows into batches of at most `max_rows`. A row waits for `max_wait`
/// at most. When `rows` is closed, the rest is sent, too. Never sends an empty
/// batch.
pub async fn batch_rows(
    mut rows: mpsc::Receiver<u32>,
    batches: mpsc::Sender<Vec<u32>>,
    max_rows: usize,
    max_wait: Duration,
) {
    let mut batch = Vec::new();
    // Every round of the loop makes a new future for each arm. A `sleep(max_wait)`
    // there starts from zero whenever a row arrives. A point in time doesn't care
    // how often we start to wait for it.
    let mut deadline = Instant::now();
    loop {
        let flush = tokio::select! {
            row = rows.recv() => match row {
                Some(row) => {
                    if batch.is_empty() {
                        deadline = Instant::now() + max_wait;
                    }
                    batch.push(row);
                    batch.len() >= max_rows
                }
                None => break,
            },
            _ = sleep_until(deadline), if !batch.is_empty() => true,
        };
        if flush && batches.send(std::mem::take(&mut batch)).await.is_err() {
            return; // nobody wants batches any more
        }
    }
    if !batch.is_empty() {
        let _ = batches.send(batch).await;
    }
}
