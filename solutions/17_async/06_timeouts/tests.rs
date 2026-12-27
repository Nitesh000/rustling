// timeouts: Testing time without waiting (one possible solution)

use std::time::Duration;

use timeouts::{Unavailable, fetch_price};
use tokio::time::{Instant, sleep};

/// A server that answers `price` after `ms` milliseconds.
async fn server(ms: u64, price: u32) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    price
}

/// Fails unless about `ms` milliseconds have passed since `start`.
fn assert_elapsed(start: Instant, ms: u64) {
    let elapsed = start.elapsed().as_millis() as u64;
    assert!(elapsed.abs_diff(ms) <= 5, "it took {elapsed} ms instead of {ms}");
}

#[tokio::test(start_paused = true)]
async fn a_fast_answer_comes_without_delay_and_without_the_backup() {
    let start = Instant::now();
    let backup = async { panic!("the expensive server was asked without need") };
    assert_eq!(fetch_price(server(10, 1), backup).await, Ok(1));
    assert_elapsed(start, 10);
}

#[tokio::test(start_paused = true)]
async fn the_main_server_has_200_ms() {
    // Both sides of the limit.
    let start = Instant::now();
    assert_eq!(fetch_price(server(190, 1), server(10, 2)).await, Ok(1));
    assert_elapsed(start, 190);

    let start = Instant::now();
    assert_eq!(fetch_price(server(210, 1), server(10, 2)).await, Ok(2));
    assert_elapsed(start, 210);
}

#[tokio::test(start_paused = true)]
async fn everything_together_has_500_ms() {
    let start = Instant::now();
    assert_eq!(fetch_price(server(9999, 1), server(290, 2)).await, Ok(2));
    assert_elapsed(start, 490);

    let start = Instant::now();
    assert_eq!(fetch_price(server(9999, 1), server(310, 2)).await, Err(Unavailable));
    assert_elapsed(start, 500);
}
