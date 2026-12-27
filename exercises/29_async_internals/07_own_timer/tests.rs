use std::future::{Future, pending, ready};
use std::pin::{Pin, pin};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use futures::executor::LocalPool;
use futures::task::LocalSpawnExt;
use own_timer::{Timer, timeout};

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

const fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// A task that writes its name into a log when it is woken.
struct Task {
    name: &'static str,
    log: Arc<Mutex<Vec<&'static str>>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.log.lock().unwrap().push(self.name);
    }
}

#[derive(Default)]
struct Log(Arc<Mutex<Vec<&'static str>>>);

impl Log {
    /// Polls a future as the task `name`.
    fn poll<F: Future + Unpin>(&self, name: &'static str, future: &mut F) -> Poll<F::Output> {
        let waker = Waker::from(Arc::new(Task { name, log: self.0.clone() }));
        Pin::new(future).poll(&mut Context::from_waker(&waker))
    }

    /// Who was woken since the last call?
    fn woken(&self) -> Vec<&'static str> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

#[test]
fn sleeps_until_the_deadline() {
    let (timer, log) = (Timer::new(), Log::default());
    let mut nap = timer.sleep(secs(5));
    assert_eq!(log.poll("a", &mut nap), Poll::Pending);
    assert_eq!(timer.advance(secs(4)), 0);
    assert_eq!(log.woken(), [""; 0], "one second is missing");
    assert_eq!(log.poll("a", &mut nap), Poll::Pending);
    assert_eq!(timer.advance(secs(1)), 1);
    assert_eq!(log.woken(), ["a"]);
    assert_eq!(log.poll("a", &mut nap), Poll::Ready(()));
    assert_eq!(timer.now(), secs(5));
    assert_eq!((timer.advance(secs(100)), log.woken().len()), (0, 0), "woken twice");
}

#[test]
fn nothing_to_wait_for() {
    let (timer, log) = (Timer::new(), Log::default());
    assert_eq!(log.poll("a", &mut timer.sleep(Duration::ZERO)), Poll::Ready(()));
    assert_eq!(timer.next_deadline(), None);
    assert_eq!(timer.waiting(), 0, "a sleep that is ready needs no place in the timer");
}

#[test]
fn the_time_counts_from_the_call_of_sleep() {
    let (timer, log) = (Timer::new(), Log::default());
    timer.advance(secs(10));
    let mut nap = timer.sleep(secs(5));
    timer.advance(secs(3));
    assert_eq!(log.poll("a", &mut nap), Poll::Pending);
    assert_eq!(timer.next_deadline(), Some(secs(15)), "10 + 5, no matter when it is polled first");
    timer.advance(secs(2));
    assert_eq!(log.poll("a", &mut nap), Poll::Ready(()));
}

#[test]
fn wakes_in_the_order_of_the_deadlines() {
    let (timer, log) = (Timer::new(), Log::default());
    let mut naps = [("c", 3), ("a", 1), ("b1", 2), ("b2", 2), ("d", 9)]
        .map(|(name, s)| (name, timer.sleep(secs(s))));
    // Polled in the opposite order, which must not matter.
    for (name, nap) in naps.iter_mut().rev() {
        assert_eq!(log.poll(name, nap), Poll::Pending);
    }
    assert_eq!(timer.next_deadline(), Some(secs(1)));
    assert_eq!(timer.advance(secs(5)), 4);
    assert_eq!(log.woken(), ["a", "b1", "b2", "c"]);
    assert_eq!(timer.next_deadline(), Some(secs(9)));
    assert_eq!(timer.waiting(), 1);
}

#[test]
fn many_polls_need_one_place_and_the_last_waker_counts() {
    let (timer, log) = (Timer::new(), Log::default());
    let mut nap = timer.sleep(secs(5));
    for name in ["old", "old", "new"] {
        assert_eq!(log.poll(name, &mut nap), Poll::Pending);
        assert_eq!(timer.waiting(), 1);
    }
    timer.advance(secs(5));
    assert_eq!(log.woken(), ["new"]);
}

#[test]
fn a_dropped_sleep_leaves_nothing_behind() {
    let (timer, log) = (Timer::new(), Log::default());
    let mut long = timer.sleep(secs(9));
    assert_eq!(log.poll("long", &mut long), Poll::Pending);
    for _ in 0..1000 {
        let mut nap = timer.sleep(secs(5));
        assert_eq!(log.poll("a", &mut nap), Poll::Pending);
    }
    assert_eq!(timer.waiting(), 1, "dropped sleeps still take up memory");
    assert_eq!(timer.next_deadline(), Some(secs(9)));
    timer.advance(secs(5));
    assert_eq!(log.woken(), [""; 0], "nobody waits for a dropped sleep");
}

#[test]
fn a_woken_task_may_use_the_timer() {
    struct Restart(Timer);
    impl Wake for Restart {
        fn wake(self: Arc<Self>) {
            drop(self.0.sleep(self.0.now()));
        }
    }
    let woken = in_time(
        || {
            let timer = Timer::new();
            let waker = Waker::from(Arc::new(Restart(timer.clone())));
            let mut nap = pin!(timer.sleep(secs(1)));
            assert_eq!(nap.as_mut().poll(&mut Context::from_waker(&waker)), Poll::Pending);
            timer.advance(secs(1))
        },
        "deadlock: `advance` still holds the lock when it calls the wakers",
    );
    assert_eq!(woken, 1);
}

#[test]
fn a_timeout_ends_an_endless_future() {
    let (timer, log) = (Timer::new(), Log::default());
    let mut call = Box::pin(timeout(&timer, secs(5), pending::<u8>()));
    assert_eq!(log.poll("a", &mut call), Poll::Pending);
    timer.advance(secs(5));
    assert_eq!(log.woken(), ["a"]);
    assert_eq!(log.poll("a", &mut call), Poll::Ready(None));
}

#[test]
fn a_timeout_lets_results_through() {
    let (timer, log) = (Timer::new(), Log::default());
    let mut call = Box::pin(timeout(&timer, secs(5), ready(7)));
    assert_eq!(log.poll("a", &mut call), Poll::Ready(Some(7)));

    let work = async {
        timer.sleep(secs(3)).await;
        "done"
    };
    let mut call = Box::pin(timeout(&timer, secs(5), work));
    assert_eq!(log.poll("a", &mut call), Poll::Pending);
    timer.advance(secs(3));
    assert_eq!(log.woken(), ["a"]);
    assert_eq!(log.poll("a", &mut call), Poll::Ready(Some("done")));
    drop(call);
    assert_eq!(timer.waiting(), 0, "the timeout is over, but it still has a place in the timer");
}

#[test]
fn a_result_in_the_last_moment_counts() {
    let (timer, log) = (Timer::new(), Log::default());
    let mut call = Box::pin(timeout(&timer, secs(5), timer.sleep(secs(5))));
    assert_eq!(log.poll("a", &mut call), Poll::Pending);
    timer.advance(secs(5));
    assert_eq!(log.poll("a", &mut call), Poll::Ready(Some(())));
}

/// Drives real tasks: run them until all wait, then jump to the next deadline.
/// That is exactly what tokio does with a paused clock.
#[test]
fn runs_a_small_program() {
    let timer = Timer::new();
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut pool = LocalPool::new();
    for (name, pause) in [("a", 2), ("b", 3)] {
        let (timer, log) = (timer.clone(), log.clone());
        let task = async move {
            for _ in 0..3 {
                timer.sleep(secs(pause)).await;
                log.lock().unwrap().push(format!("{name} at {}", timer.now().as_secs()));
            }
        };
        pool.spawner().spawn_local(task).unwrap();
    }
    pool.run_until_stalled();
    while let Some(deadline) = timer.next_deadline() {
        timer.advance(deadline - timer.now());
        pool.run_until_stalled();
    }
    let log = log.lock().unwrap();
    // At 6 both are due. "b" went to sleep at 3 and "a" at 4, so "b" comes first.
    assert_eq!(*log, ["a at 2", "b at 3", "a at 4", "b at 6", "a at 6", "b at 9"]);
}
