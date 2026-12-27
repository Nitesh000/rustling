// timeouts: Testing time without waiting
//
// Everything that uses the network needs a time limit. `tokio::time::timeout`
// gives one to any future. But how do you test 30 seconds in no time?
//
// With `start_paused = true` the clock of tokio stands still. When all tasks wait
// for a timer, it jumps to the next one. A test of an hour takes a millisecond,
// and gives the same result every time:
//
//     let start = Instant::now();              // tokio's Instant, not std's
//     sleep(Duration::from_secs(3600)).await;  // returns immediately
//     start.elapsed()                          // one hour
//
// The clock works in steps of 1 ms, so stay a few milliseconds away from the
// limits, and allow a small difference when you compare an elapsed time.
//
// YOUR TASK: timeouts.rs is correct. Write tests that pass on it and fail on
// every wrong version we have. Test what comes back AND when it comes back.
//
// Check it:  cargo run -- check timeouts
// Stuck?     cargo run -- hint timeouts

use std::time::Duration;

use timeouts::fetch_price;
use tokio::time::sleep;

/// A server that answers `price` after `ms` milliseconds.
async fn server(ms: u64, price: u32) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    price
}

#[tokio::test(start_paused = true)]
async fn a_fast_server_answers() {
    assert_eq!(fetch_price(server(10, 1), server(10, 2)).await, Ok(1));
}

// TODO: more tests
