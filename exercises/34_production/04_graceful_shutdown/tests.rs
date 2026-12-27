use graceful_shutdown::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep};
use tokio_util::sync::CancellationToken;

const fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

/// The number of a job is the time it takes in seconds.
async fn work(job: u32) {
    sleep(secs(job.into())).await;
}

#[tokio::test(start_paused = true)]
async fn without_a_signal_everything_gets_done() {
    let (tx, rx) = mpsc::channel(10);
    for job in [3, 1, 2] {
        tx.send(job).await.unwrap();
    }
    drop(tx);
    let start = Instant::now();
    let report = run_worker(rx, work, CancellationToken::new(), secs(1)).await;
    assert_eq!(
        report,
        Report {
            finished: 3,
            ..Default::default()
        },
        "the grace period only matters after a signal"
    );
    assert_eq!(start.elapsed(), secs(3), "the jobs run at the same time");
}

#[tokio::test(start_paused = true)]
async fn running_jobs_may_finish_and_slow_ones_are_aborted() {
    let (tx, rx) = mpsc::channel(10);
    for job in [2, 5, 100] {
        tx.send(job).await.unwrap();
    }
    let stop = CancellationToken::new();
    let worker = tokio::spawn(run_worker(rx, work, stop.clone(), secs(10)));
    sleep(secs(1)).await;
    let start = Instant::now();
    stop.cancel();
    let report = worker.await.unwrap();
    assert_eq!(
        report,
        Report {
            finished: 2,
            aborted: 1,
            ..Default::default()
        }
    );
    assert_eq!(
        start.elapsed(),
        secs(10),
        "one grace period for all jobs together, not one for each"
    );
}

#[tokio::test(start_paused = true)]
async fn it_leaves_as_soon_as_the_last_job_is_done() {
    let (tx, rx) = mpsc::channel(10);
    tx.send(4).await.unwrap();
    let stop = CancellationToken::new();
    let worker = tokio::spawn(run_worker(rx, work, stop.clone(), secs(30)));
    sleep(secs(1)).await;
    stop.cancel();
    let start = Instant::now();
    assert_eq!(
        worker.await.unwrap(),
        Report {
            finished: 1,
            ..Default::default()
        }
    );
    assert_eq!(
        start.elapsed(),
        secs(3),
        "don't sleep through the whole grace period"
    );
}

#[tokio::test(start_paused = true)]
async fn jobs_in_the_channel_are_handed_back() {
    let (tx, rx) = mpsc::channel(10);
    for job in [7, 8, 9] {
        tx.send(job).await.unwrap();
    }
    let stop = CancellationToken::new();
    stop.cancel(); // the signal is older than the worker
    let started = Arc::new(AtomicUsize::new(0));
    let counter = started.clone();
    let handler = move |job| {
        counter.fetch_add(1, Ordering::SeqCst);
        work(job)
    };
    let report = run_worker(rx, handler, stop, secs(10)).await;
    assert_eq!(
        report,
        Report {
            unstarted: vec![7, 8, 9],
            ..Default::default()
        },
        "after the signal no job may start"
    );
    assert_eq!(started.load(Ordering::SeqCst), 0);
    assert!(
        tx.send(1).await.is_err(),
        "senders must notice that nobody works any more"
    );
}

#[tokio::test(start_paused = true)]
async fn a_signal_also_ends_the_wait_after_the_channel_was_closed() {
    let (tx, rx) = mpsc::channel(10);
    tx.send(1000).await.unwrap();
    drop(tx);
    let stop = CancellationToken::new();
    let worker = tokio::spawn(run_worker(rx, work, stop.clone(), secs(10)));
    sleep(secs(1)).await;
    let start = Instant::now();
    stop.cancel();
    assert_eq!(
        worker.await.unwrap(),
        Report {
            aborted: 1,
            ..Default::default()
        }
    );
    assert_eq!(start.elapsed(), secs(10));
}

#[tokio::test(start_paused = true)]
async fn one_panic_does_not_take_the_others_down() {
    let (tx, rx) = mpsc::channel(10);
    for job in [1, 13, 2] {
        tx.send(job).await.unwrap();
    }
    drop(tx);
    let handler = |job| async move {
        assert_ne!(job, 13, "this panic is part of the test");
        work(job).await;
    };
    let report = run_worker(rx, handler, CancellationToken::new(), secs(1)).await;
    assert_eq!(
        report,
        Report {
            finished: 2,
            failed: 1,
            ..Default::default()
        }
    );
}

#[tokio::test(start_paused = true)]
async fn aborted_jobs_are_really_gone() {
    struct Guard(Arc<Mutex<Vec<&'static str>>>);
    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.lock().unwrap().push("cleaned up");
        }
    }
    let (tx, rx) = mpsc::channel(10);
    tx.send(100).await.unwrap();
    let log = Arc::new(Mutex::new(vec![]));
    let l = log.clone();
    let handler = move |job| {
        let guard = Guard(l.clone());
        async move {
            let _guard = guard;
            work(job).await;
        }
    };
    let stop = CancellationToken::new();
    let worker = tokio::spawn(run_worker(rx, handler, stop.clone(), secs(1)));
    sleep(secs(1)).await;
    stop.cancel();
    worker.await.unwrap();
    assert_eq!(
        *log.lock().unwrap(),
        ["cleaned up"],
        "the task must have ended before run_worker returns"
    );
}
