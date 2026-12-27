use std::time::Duration;

use selecting::batch_rows;
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep};

/// Milliseconds since `start`, rounded to 10. The clock is paused in these tests:
/// it jumps forward when all tasks wait, so nothing here takes real time.
fn since(start: Instant) -> u128 {
    (start.elapsed().as_millis() + 5) / 10 * 10
}

/// Sends rows, each after a pause in milliseconds. Returns the batches and when
/// they came.
async fn run(rows: Vec<(u64, u32)>, max_rows: usize, max_wait: u64) -> Vec<(u128, Vec<u32>)> {
    let start = Instant::now();
    let (row_tx, row_rx) = mpsc::channel(1);
    let (batch_tx, mut batch_rx) = mpsc::channel(100);
    tokio::spawn(batch_rows(row_rx, batch_tx, max_rows, Duration::from_millis(max_wait)));
    tokio::spawn(async move {
        for (pause, row) in rows {
            sleep(Duration::from_millis(pause)).await;
            row_tx.send(row).await.expect("`batch_rows` ended too early");
        }
    });
    let mut batches = Vec::new();
    while let Some(batch) = batch_rx.recv().await {
        batches.push((since(start), batch));
    }
    batches
}

#[tokio::test(start_paused = true)]
async fn a_full_batch_is_sent_at_once() {
    let batches = run(vec![(10, 1), (10, 2), (10, 3), (10, 4)], 2, 1000).await;
    assert_eq!(batches, [(20, vec![1, 2]), (40, vec![3, 4])]);
}

#[tokio::test(start_paused = true)]
async fn a_lonely_row_waits_for_the_limit() {
    let batches = run(vec![(10, 1), (500, 2)], 10, 100).await;
    assert_eq!(batches, [(110, vec![1]), (510, vec![2])]);
}

#[tokio::test(start_paused = true)]
async fn the_rest_is_sent_at_the_end() {
    assert_eq!(run(vec![(10, 1), (10, 2), (10, 3)], 2, 1000).await[1], (30, vec![3]));
    assert_eq!(run(vec![], 2, 1000).await, [], "no rows, no batches");
}

#[tokio::test(start_paused = true)]
async fn the_limit_counts_from_the_first_row() {
    // A row every 60 ms. The first one comes at 60 and may wait until 160.
    let batches = run((1..=5).map(|n| (60, n)).collect(), 100, 100).await;
    assert_eq!(
        batches[0],
        (160, vec![1, 2]),
        "(time, batch): row 1 came after 60 ms and may wait for 100 ms, even if others follow"
    );
    // Row 3 comes at 180, so the second batch is due at 280.
    assert_eq!(batches[1], (280, vec![3, 4]), "the second batch has a limit of its own");
    assert_eq!(batches[2], (300, vec![5]));
}
