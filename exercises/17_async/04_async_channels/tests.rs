use std::time::Duration;

use async_channels::{Stock, StockError};
use futures::FutureExt;
use futures::future::join_all;
use tokio::time::timeout;

// The clock is paused: if everybody waits, the timeouts fire at once.
const LIMIT: Duration = Duration::from_secs(5);

#[tokio::test(start_paused = true)]
async fn add_and_take() {
    let (stock, _actor) = Stock::start();
    stock.add("bolt", 5).await.unwrap();
    stock.add("nut", 1).await.unwrap();
    stock.add("bolt", 5).await.unwrap();
    assert_eq!(stock.take("bolt", 3).await, Ok(7), "5 + 5 - 3");
    assert_eq!(stock.take("bolt", 7).await, Ok(0));
    assert_eq!(stock.take("nut", 1).await, Ok(0));
}

#[tokio::test(start_paused = true)]
async fn takes_all_or_nothing() {
    let (stock, _actor) = Stock::start();
    stock.add("bolt", 5).await.unwrap();
    assert_eq!(stock.take("bolt", 6).await, Err(StockError::NotEnough(5)));
    assert_eq!(stock.take("bolt", 5).await, Ok(0), "the refused order must not change the stock");
    assert_eq!(stock.take("screw", 1).await, Err(StockError::NotEnough(0)));
}

#[tokio::test(start_paused = true)]
async fn many_tasks_share_one_actor() {
    let (stock, _actor) = Stock::start();
    stock.add("bolt", 60).await.unwrap();
    let orders = (0..100).map(|_| {
        let stock = stock.clone();
        tokio::spawn(async move { stock.take("bolt", 1).await })
    });
    let results = join_all(orders).await;
    let sold = results.iter().filter(|r| r.as_ref().unwrap().is_ok()).count();
    assert_eq!(sold, 60, "60 bolts for 100 customers");
}

#[tokio::test(start_paused = true)]
async fn the_actor_ends_with_the_last_handle() {
    let (stock, actor) = Stock::start();
    let clone = stock.clone();
    drop(stock);
    clone.add("bolt", 1).await.unwrap();
    assert_eq!(clone.take("bolt", 1).await, Ok(0), "one handle is left, so the actor must live");
    drop(clone);
    let ended = timeout(LIMIT, actor).await.expect("nobody can send any more, but the actor runs");
    ended.expect("the actor panicked");
}

#[tokio::test(start_paused = true)]
async fn an_impatient_caller_does_no_harm() {
    let (stock, _actor) = Stock::start();
    stock.add("bolt", 5).await.unwrap();
    // Starts the call and drops it while it waits for the answer.
    assert!(stock.take("bolt", 1).now_or_never().is_none());
    assert_eq!(
        stock.take("bolt", 1).await,
        Ok(3),
        "the first caller didn't wait for the answer. Did that stop the actor?"
    );
}

#[tokio::test(start_paused = true)]
async fn a_dead_actor_is_an_error() {
    let (stock, actor) = Stock::start();
    actor.abort();
    let _ = actor.await;
    assert_eq!(stock.add("bolt", 1).await, Err(StockError::Closed));
    let taken = timeout(LIMIT, stock.take("bolt", 1)).await.expect("waits for a dead actor");
    assert_eq!(taken, Err(StockError::Closed));
}

#[tokio::test(start_paused = true)]
async fn an_actor_that_dies_before_it_answers() {
    let (stock, actor) = Stock::start();
    let mut call = Box::pin(stock.take("bolt", 1));
    assert!((&mut call).now_or_never().is_none(), "the actor hasn't run yet");
    actor.abort();
    let taken = timeout(LIMIT, call).await.expect("waits for a dead actor");
    assert_eq!(taken, Err(StockError::Closed));
}
