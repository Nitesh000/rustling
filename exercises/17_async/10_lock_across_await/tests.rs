use std::sync::Arc;

use futures::future::join_all;
use lock_across_await::Rates;
use tokio::time::Instant;

/// Milliseconds since `start`, rounded to 10. The clock is paused in these tests:
/// it jumps forward when all tasks wait, so nothing here takes real time.
fn since(start: Instant) -> u128 {
    (start.elapsed().as_millis() + 5) / 10 * 10
}

#[tokio::test(start_paused = true)]
async fn a_rate_is_fetched_once() {
    let rates = Rates::default();
    let start = Instant::now();
    assert_eq!(rates.get("EUR").await, 236);
    assert_eq!(since(start), 100);
    assert_eq!(rates.get("EUR").await, 236);
    assert_eq!(since(start), 100, "the second answer comes from memory");
    assert_eq!(rates.source.requests(), 1);
}

#[tokio::test(start_paused = true)]
async fn preload_works_in_the_background() {
    let rates = Arc::new(Rates::default());
    let task = rates.clone().preload("USD".to_string());
    assert_eq!(task.await.unwrap(), 236);
    assert_eq!(rates.get("USD").await, 236);
    assert_eq!(rates.source.requests(), 1);
}

#[tokio::test(start_paused = true)]
async fn new_currencies_dont_wait_for_each_other() {
    let rates = Rates::default();
    let names: Vec<_> = ('A'..='J').map(String::from).collect();
    let start = Instant::now();
    let results = join_all(names.iter().map(|name| rates.get(name))).await;
    assert_eq!(results, (65..=74).collect::<Vec<_>>());
    assert_eq!(
        since(start),
        100,
        "ten requests of 100 ms can run side by side. Who holds the lock while waiting?"
    );
}

#[tokio::test(start_paused = true)]
async fn a_known_rate_doesnt_wait_for_a_new_one() {
    let rates = Rates::default();
    rates.get("EUR").await;
    let start = Instant::now();
    let known = async {
        tokio::task::yield_now().await;
        rates.get("EUR").await;
        since(start)
    };
    let (_, waited) = tokio::join!(rates.get("CHF"), known);
    assert_eq!(waited, 0, "EUR is known, but the task had to wait until CHF was fetched");
}
