use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use pipeline::process;

/// Runs `work` on a thread of its own, so that a hang fails the test instead of
/// freezing it.
fn in_time<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, why: &str) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || tx.send(work()));
    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => panic!("still not finished after 3 seconds: {why}"),
        Err(RecvTimeoutError::Disconnected) => panic!("the code panicked, see the message above"),
    }
}

type Never = std::convert::Infallible;

#[test]
fn results_keep_the_order_of_the_input() {
    let result = in_time(
        || {
            process(0..500u64, 4, 8, |n| {
                // Even items are slower, so the workers overtake each other.
                if n % 2 == 0 {
                    thread::sleep(Duration::from_micros(200));
                }
                Ok::<_, Never>(n * n)
            })
        },
        "every loop over a channel ends only when all its senders are dropped",
    );
    assert_eq!(result.unwrap(), (0..500).map(|n| n * n).collect::<Vec<u64>>());
}

#[test]
fn small_inputs() {
    let (none, one) = in_time(
        || {
            let double = |n: i32| Ok::<_, Never>(n * 2);
            (process(std::iter::empty(), 3, 1, double), process([21].into_iter(), 3, 1, double))
        },
        "an input shorter than the number of workers must work",
    );
    assert_eq!(none.unwrap(), []);
    assert_eq!(one.unwrap(), [42]);
}

#[test]
fn the_workers_work_at_the_same_time() {
    let met = in_time(
        || {
            let (started, changed) = (Mutex::new(0), Condvar::new());
            process(0..3, 3, 1, |_| {
                let mut n = started.lock().unwrap();
                *n += 1;
                changed.notify_all();
                let limit = Duration::from_secs(1);
                let (_n, wait) = changed.wait_timeout_while(n, limit, |n| *n < 3).unwrap();
                Ok::<_, Never>(!wait.timed_out())
            })
        },
        "three jobs for three workers",
    );
    assert_eq!(met.unwrap(), [true; 3], "three workers should have been busy at once");
}

#[test]
fn a_slow_worker_slows_down_the_reader() {
    const WORKERS: usize = 2;
    const QUEUE: usize = 3;
    let most = in_time(
        || {
            let (read, finished) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let most = AtomicUsize::new(0);
            let input = (0..1000).inspect(|_| {
                read.fetch_add(1, Ordering::SeqCst);
            });
            process(input, WORKERS, QUEUE, |n| {
                if n < 4 {
                    thread::sleep(Duration::from_millis(20));
                }
                let read = read.load(Ordering::SeqCst);
                let open = read.saturating_sub(finished.load(Ordering::SeqCst));
                most.fetch_max(open, Ordering::SeqCst);
                finished.fetch_add(1, Ordering::SeqCst);
                Ok::<_, Never>(())
            })
            .unwrap();
            most.into_inner()
        },
        "every loop over a channel ends only when all its senders are dropped",
    );
    // The queue, one item for each worker and one for the reader, and a bit of room.
    let allowed = QUEUE + 2 * WORKERS + 1;
    assert!(
        most <= allowed,
        "{most} items had been read but not finished. With a queue of {QUEUE} it should be \
         {allowed} at most, or a large input fills the memory"
    );
}

#[test]
fn an_error_stops_an_endless_input() {
    let result = in_time(
        || process(0u64.., 4, 4, |n| if n == 100 { Err(format!("bad item {n}")) } else { Ok(n) }),
        "after an error the reader has to stop. This input never ends",
    );
    assert_eq!(result, Err("bad item 100".to_string()));
}

#[test]
fn the_earliest_error_wins() {
    let result = in_time(
        || {
            // Item 3 fails only after item 4 has failed.
            let (four_failed, changed) = (Mutex::new(false), Condvar::new());
            process(0.., 2, 2, |n| match n {
                3 => {
                    let guard = four_failed.lock().unwrap();
                    let limit = Duration::from_secs(1);
                    drop(changed.wait_timeout_while(guard, limit, |failed| !*failed).unwrap());
                    Err(3)
                }
                4 => {
                    *four_failed.lock().unwrap() = true;
                    changed.notify_all();
                    Err(4)
                }
                n => Ok(n),
            })
        },
        "after an error the reader has to stop. This input never ends",
    );
    assert_eq!(result, Err(3), "4 failed sooner, but 3 comes first in the input");
}

#[test]
fn a_panic_reaches_the_caller() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let result = in_time(
        move || {
            let work = move |n: u32| -> Result<u32, Never> {
                counter.fetch_add(1, Ordering::SeqCst);
                if n == 5 { panic!("planned panic of the test") } else { Ok(n) }
            };
            thread::spawn(move || process(0..1000, 1, 1, work)).join()
        },
        "the only worker panicked, and the reader waits for a place in the queue forever. \
         Who still owns a receiver?",
    );
    assert!(result.is_err(), "a panic in `work` must not look like a success");
    assert_eq!(calls.load(Ordering::SeqCst), 6);
}
