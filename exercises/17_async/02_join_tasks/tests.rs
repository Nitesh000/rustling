use join_tasks::api::{Api, ApiError};
use join_tasks::{load_dashboard, load_prices};
use tokio::time::Instant;

/// Milliseconds since `start`, rounded to 10. The clock is paused in these tests:
/// it jumps forward when all tasks wait, so nothing here takes real time.
fn since(start: Instant) -> u128 {
    (start.elapsed().as_millis() + 5) / 10 * 10
}

#[tokio::test(start_paused = true)]
async fn the_dashboard_is_complete() {
    let dashboard = load_dashboard(&Api, 7).await.unwrap();
    assert_eq!(dashboard.name, "user7");
    assert_eq!(dashboard.orders, [70, 71]);
    assert_eq!(dashboard.unread, 14);
}

#[tokio::test(start_paused = true)]
async fn the_dashboard_waits_only_for_the_slowest_part() {
    let start = Instant::now();
    load_dashboard(&Api, 7).await.unwrap();
    assert_eq!(since(start), 300, "the slowest service needs 300 ms. More means waiting in line");
}

#[tokio::test(start_paused = true)]
async fn an_error_is_reported_at_once() {
    let start = Instant::now();
    let error = load_dashboard(&Api, 0).await.unwrap_err();
    assert_eq!(error, ApiError("no such user"));
    assert_eq!(since(start), 100, "the error was known after 100 ms, so why wait longer?");

    let start = Instant::now();
    assert_eq!(load_dashboard(&Api, 13).await, Err(ApiError("the mailbox is broken")));
    assert_eq!(since(start), 300);
}

#[tokio::test(start_paused = true)]
async fn prices_keep_their_order() {
    let prices = load_prices(&Api, &[5, 1, 9, 2]).await;
    assert_eq!(prices, [500, 100, 900, 200], "in the order of the items, not of the answers");
    assert_eq!(load_prices(&Api, &[]).await, []);
}

#[tokio::test(start_paused = true)]
async fn prices_are_loaded_at_the_same_time() {
    let start = Instant::now();
    load_prices(&Api, &[5, 1, 9, 2]).await;
    assert_eq!(since(start), 90, "the slowest price takes 90 ms");
}
