use std::cell::Cell;
use std::time::Duration;

use semaphores::download_all;
use tokio::time::{Instant, sleep};

/// Milliseconds since `start`, rounded to 10. The clock is paused in these tests:
/// it jumps forward when all tasks wait, so nothing here takes real time.
fn since(start: Instant) -> u128 {
    (start.elapsed().as_millis() + 5) / 10 * 10
}

/// Downloads `count` files of 100 ms each. Returns how many ran at once, and how
/// long it took.
async fn measure(count: usize, limit: usize) -> (usize, u128) {
    let (active, most) = (Cell::new(0), Cell::new(0));
    let start = Instant::now();
    let results = download_all(&vec!["file"; count], limit, |_| async {
        active.set(active.get() + 1);
        most.set(most.get().max(active.get()));
        sleep(Duration::from_millis(100)).await;
        active.set(active.get() - 1);
    })
    .await;
    assert_eq!(results.len(), count);
    (most.get(), since(start))
}

#[tokio::test(start_paused = true)]
async fn the_limit_is_respected() {
    let (most, _) = measure(10, 3).await;
    assert_eq!(most, 3, "downloads at the same time. How long does each task keep its permit?");
}

#[tokio::test(start_paused = true)]
async fn the_limit_is_used_fully() {
    assert_eq!(measure(10, 3).await.1, 400, "10 files in groups of 3 need 4 rounds of 100 ms");
    assert_eq!(measure(4, 1).await.1, 400);
    assert_eq!(measure(4, 100).await, (4, 100));
}

#[tokio::test(start_paused = true)]
async fn the_results_keep_their_order() {
    let urls = ["30", "10", "20"];
    let results = download_all(&urls, 2, |url| async move {
        sleep(Duration::from_millis(url.parse().unwrap())).await;
        format!("file {url}")
    })
    .await;
    assert_eq!(results, ["file 30", "file 10", "file 20"]);
}
