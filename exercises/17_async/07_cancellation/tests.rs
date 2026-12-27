use std::sync::Arc;
use std::time::Duration;

use cancellation::Worker;
use cancellation::shop::Shop;
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep, timeout};

/// Milliseconds since `start`, rounded to 10. The clock is paused in these tests:
/// it jumps forward when all tasks wait, so nothing here takes real time.
fn since(start: Instant) -> u128 {
    (start.elapsed().as_millis() + 5) / 10 * 10
}

fn shop_with_orders(count: u32) -> (Arc<Shop>, mpsc::Sender<u32>, Worker) {
    let shop = Arc::new(Shop::default());
    let (tx, rx) = mpsc::channel(100);
    (1..=count).for_each(|order| tx.try_send(order).unwrap());
    let worker = Worker::start(shop.clone(), rx);
    (shop, tx, worker)
}

async fn shutdown(worker: Worker) {
    let limit = Duration::from_secs(10);
    timeout(limit, worker.shutdown()).await.expect("`shutdown` never returns");
}

#[tokio::test(start_paused = true)]
async fn orders_are_charged_and_shipped() {
    let (shop, _orders, _worker) = shop_with_orders(2);
    sleep(Duration::from_millis(450)).await;
    assert_eq!(shop.log(), ["charged 1", "shipped 1", "charged 2", "shipped 2"]);
}

#[tokio::test(start_paused = true)]
async fn the_current_order_is_finished() {
    // One order has been charged after 150 ms, and shipping has begun. Repeated,
    // because `select!` chooses at random when several futures are ready.
    for _ in 0..20 {
        let start = Instant::now();
        let (shop, _orders, worker) = shop_with_orders(5);
        sleep(Duration::from_millis(150)).await;
        shutdown(worker).await;
        let log = shop.log();
        assert!(log.contains(&"shipped 1".to_string()), "customer 1 has paid for nothing: {log:?}");
        assert_eq!(log, ["charged 1", "shipped 1"], "no other order may start after the shutdown");
        assert_eq!(since(start), 200, "`shutdown` returns when the current order is done");
    }
}

#[tokio::test(start_paused = true)]
async fn an_order_that_is_not_charged_yet_is_finished_too() {
    let (shop, _orders, worker) = shop_with_orders(2);
    sleep(Duration::from_millis(50)).await;
    shutdown(worker).await;
    assert_eq!(shop.log(), ["charged 1", "shipped 1"]);
}

#[tokio::test(start_paused = true)]
async fn an_idle_worker_stops_immediately() {
    let (shop, orders, worker) = shop_with_orders(0);
    sleep(Duration::from_millis(50)).await;
    let start = Instant::now();
    shutdown(worker).await;
    assert_eq!(since(start), 0);
    assert!(shop.log().is_empty());
    assert!(orders.is_closed(), "the worker still runs after `shutdown`");
}

#[tokio::test(start_paused = true)]
async fn a_closed_queue_ends_the_worker() {
    let (shop, orders, worker) = shop_with_orders(1);
    drop(orders);
    sleep(Duration::from_millis(250)).await;
    shutdown(worker).await;
    assert_eq!(shop.log(), ["charged 1", "shipped 1"]);
}
