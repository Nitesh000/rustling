// selecting: The batch that waits forever
//
// `tokio::select!` waits for several futures and runs the arm of the first one
// that is ready. The other futures are dropped:
//
//     tokio::select! {
//         message = rx.recv() => ...,
//         _ = sleep(limit), if we_need_a_limit => ...,
//     }
//
// Saving 100 rows at once is much cheaper than saving them one by one. So
// `batch_rows` collects rows and passes them on in batches: when a batch is full,
// or when its FIRST row has waited for `max_wait`.
//
// In quiet nights all is well. By day, when a row arrives every few milliseconds,
// customers wait far too long for their data.
//
// YOUR TASK: find out why the time limit doesn't work on a busy day. Repair it.
//
// Check it:  cargo run -- check selecting
// Stuck?     cargo run -- hint selecting

use std::time::Duration;

use tokio::sync::mpsc;
use tokio::time::sleep;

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
    loop {
        let flush = tokio::select! {
            row = rows.recv() => match row {
                Some(row) => {
                    batch.push(row);
                    batch.len() >= max_rows
                }
                None => break,
            },
            _ = sleep(max_wait), if !batch.is_empty() => true,
        };
        if flush && batches.send(std::mem::take(&mut batch)).await.is_err() {
            return; // nobody wants batches any more
        }
    }
    if !batch.is_empty() {
        let _ = batches.send(batch).await;
    }
}
