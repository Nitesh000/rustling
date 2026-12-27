use std::future::{Future, poll_fn, ready};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::thread;
use std::time::Duration;

use mini_executor::{Executor, block_on};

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

const LOST: &str = "a task was woken, but nobody polled it again";

/// Is pending once, and wakes the task during that poll.
fn yield_now() -> impl Future<Output = ()> + Send {
    let mut yielded = false;
    poll_fn(move |cx| {
        if yielded {
            return Poll::Ready(());
        }
        yielded = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    })
}

/// Is ready when another thread says so, after `ms` milliseconds.
fn other_thread(ms: u64, polls: Arc<AtomicUsize>) -> impl Future<Output = ()> + Send {
    let shared = Arc::new(Mutex::new((false, None::<Waker>)));
    let mut started = false;
    poll_fn(move |cx| {
        polls.fetch_add(1, Ordering::SeqCst);
        let mut state = shared.lock().unwrap();
        if state.0 {
            return Poll::Ready(());
        }
        state.1 = Some(cx.waker().clone());
        if !started {
            started = true;
            let shared = shared.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(ms));
                let mut state = shared.lock().unwrap();
                state.0 = true;
                state.1.take().unwrap().wake();
            });
        }
        Poll::Pending
    })
}

#[test]
fn block_on_returns_the_result() {
    assert_eq!(in_time(|| block_on(ready(7)), LOST), 7);
    let sum = in_time(
        || {
            block_on(async {
                let numbers = vec![1, 2, 3];
                yield_now().await;
                numbers.iter().sum::<i32>()
            })
        },
        LOST,
    );
    assert_eq!(sum, 6);
}

#[test]
fn block_on_sleeps_until_it_is_woken() {
    let polls = Arc::new(AtomicUsize::new(0));
    let future = other_thread(50, polls.clone());
    in_time(move || block_on(future), LOST);
    let polls = polls.load(Ordering::SeqCst);
    assert!(polls < 10, "{polls} polls. One to start and one after the wake-up are enough");
}

/// Runs tasks that write into a common log, and returns the log.
fn log_of(names: &[&'static str], steps: usize) -> Vec<String> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut executor = Executor::new();
    for &name in names {
        let log = log.clone();
        executor.spawn(async move {
            for step in 1..=steps {
                log.lock().unwrap().push(format!("{name}{step}"));
                yield_now().await;
            }
        });
    }
    assert!(log.lock().unwrap().is_empty(), "tasks run in `run`, not in `spawn`");
    executor.run();
    Arc::into_inner(log).expect("a finished task was not dropped").into_inner().unwrap()
}

#[test]
fn tasks_take_turns() {
    let log = in_time(|| log_of(&["a", "b"], 3), LOST);
    assert_eq!(log, ["a1", "b1", "a2", "b2", "a3", "b3"]);
}

#[test]
fn no_tasks_no_work() {
    in_time(|| Executor::new().run(), "without tasks `run` returns immediately");
}

#[test]
fn a_waiting_task_doesnt_stop_the_others() {
    let log = in_time(
        || {
            let log = Arc::new(Mutex::new(Vec::new()));
            let mut executor = Executor::new();
            let (slow, fast) = (log.clone(), log.clone());
            let polls = Arc::new(AtomicUsize::new(0));
            let counter = polls.clone();
            executor.spawn(async move {
                other_thread(50, counter).await;
                slow.lock().unwrap().push("slow");
            });
            executor.spawn(async move { fast.lock().unwrap().push("fast") });
            executor.run();
            assert_eq!(polls.load(Ordering::SeqCst), 2, "poll a task only when it was woken");
            log.lock().unwrap().clone()
        },
        LOST,
    );
    assert_eq!(log, ["fast", "slow"]);
}

#[test]
fn many_wake_ups_need_one_poll() {
    let polls = in_time(
        || {
            let polls = Arc::new(AtomicUsize::new(0));
            let counter = polls.clone();
            let mut executor = Executor::new();
            executor.spawn(poll_fn(move |cx| {
                if counter.fetch_add(1, Ordering::SeqCst) == 0 {
                    (0..5).for_each(|_| cx.waker().wake_by_ref());
                    return Poll::Pending;
                }
                // Stay pending as long as the wake-ups of the first poll last.
                if counter.load(Ordering::SeqCst) < 3 {
                    cx.waker().wake_by_ref();
                    return Poll::Pending;
                }
                Poll::Ready(())
            }));
            // Runs once between two polls of the first task, if that is queued once.
            let (seen, counter) = (Arc::new(Mutex::new(Vec::new())), polls.clone());
            let log = seen.clone();
            executor.spawn(async move {
                for _ in 0..3 {
                    log.lock().unwrap().push(counter.load(Ordering::SeqCst));
                    yield_now().await;
                }
            });
            executor.run();
            seen.lock().unwrap().clone()
        },
        LOST,
    );
    assert_eq!(polls, [1, 2, 3], "five wake-ups in a row should queue the task only once");
}

#[test]
fn a_late_wake_up_of_a_finished_task_is_harmless() {
    let finished = in_time(
        || {
            let finished = Arc::new(AtomicUsize::new(0));
            let waker = Arc::new(Mutex::new(None::<Waker>));
            let mut executor = Executor::new();
            let (first, stored) = (finished.clone(), waker.clone());
            executor.spawn(poll_fn(move |cx| {
                *stored.lock().unwrap() = Some(cx.waker().clone());
                first.fetch_add(1, Ordering::SeqCst);
                Poll::Ready(())
            }));
            let second = finished.clone();
            executor.spawn(async move {
                // The first task is finished. Wake it all the same.
                waker.lock().unwrap().as_ref().unwrap().wake_by_ref();
                yield_now().await;
                yield_now().await;
                second.fetch_add(1, Ordering::SeqCst);
            });
            executor.run();
            finished.load(Ordering::SeqCst)
        },
        LOST,
    );
    assert_eq!(finished, 2, "`run` has to wait for the second task");
}
