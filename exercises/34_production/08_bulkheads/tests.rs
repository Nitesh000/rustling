use bulkheads::*;
use std::future::pending;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;
use tokio::time::{Instant, sleep, timeout};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn shop() -> Arc<Bulkheads> {
    Arc::new(Bulkheads::new(
        &[("payments", 3), ("recommendations", 2)],
        ms(100),
    ))
}

/// A test that would hang fails after an hour of paused time instead.
async fn soon<T>(what: &str, f: impl Future<Output = T>) -> T {
    match timeout(Duration::from_secs(3600), f).await {
        Ok(t) => t,
        Err(_) => panic!("{what}: still waiting after an hour"),
    }
}

#[tokio::test(start_paused = true)]
async fn payments_work_while_recommendations_hang() {
    let b = shop();
    for _ in 0..50 {
        let b = b.clone();
        tokio::spawn(async move { b.run("recommendations", pending::<()>()).await });
    }
    sleep(ms(10)).await;
    let start = Instant::now();
    let paid = soon("payment", b.run("payments", async { "paid" })).await;
    assert_eq!(paid, Ok("paid"));
    assert_eq!(
        start.elapsed(),
        Duration::ZERO,
        "the payment had to wait for a service that it doesn't need"
    );
}

#[tokio::test(start_paused = true)]
async fn a_full_room_rejects_after_the_longest_wait() {
    let b = shop();
    for _ in 0..2 {
        let b = b.clone();
        tokio::spawn(async move { b.run("recommendations", pending::<()>()).await });
    }
    sleep(ms(10)).await;
    let start = Instant::now();
    let result = soon("third call", b.run("recommendations", async {})).await;
    assert_eq!(
        result,
        Err(Rejected::Full),
        "both places are taken, the third call must give up"
    );
    assert_eq!(start.elapsed(), b.max_wait());
}

#[tokio::test(start_paused = true)]
async fn the_limit_holds_and_waiting_calls_get_their_turn() {
    let b = shop();
    let (running, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut tasks = vec![];
    for _ in 0..6 {
        let (b, running, most) = (b.clone(), running.clone(), most.clone());
        tasks.push(tokio::spawn(async move {
            b.run("payments", async {
                most.fetch_max(running.fetch_add(1, SeqCst) + 1, SeqCst);
                sleep(ms(50)).await;
                running.fetch_sub(1, SeqCst);
            })
            .await
        }));
    }
    for task in tasks {
        assert_eq!(
            soon("payment", task).await.unwrap(),
            Ok(()),
            "a place became free after 50 ms, in time for everybody"
        );
    }
    assert_eq!(
        most.load(SeqCst),
        3,
        "the limit for payments is 3 at a time"
    );
}

#[tokio::test(start_paused = true)]
async fn the_wait_is_limited_not_the_call() {
    let result = soon(
        "slow call",
        shop().run("payments", async {
            sleep(ms(5000)).await;
            7
        }),
    )
    .await;
    assert_eq!(
        result,
        Ok(7),
        "max_wait is about the queue. A call that has started may finish"
    );
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_call_gives_its_place_back() {
    let b = shop();
    for _ in 0..5 {
        let gave_up = timeout(ms(10), b.run("recommendations", pending::<()>())).await;
        assert!(gave_up.is_err());
    }
    assert_eq!(
        soon("call", b.run("recommendations", async { 1 })).await,
        Ok(1)
    );
}

#[tokio::test(start_paused = true)]
async fn unknown_dependencies_are_refused() {
    assert_eq!(shop().run("typo", async {}).await, Err(Rejected::Unknown));
}
