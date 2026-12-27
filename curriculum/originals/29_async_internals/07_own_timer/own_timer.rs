// own_timer: Build the clock of a runtime
//
// How does `sleep` work? Not with a thread for each sleeping task. A runtime has
// one timer. It keeps all deadlines with their wakers in sorted order, and when
// time goes on, it wakes the tasks whose deadline has passed.
//
// Our timer works like tokio's paused clock: time moves only when somebody calls
// `advance`. So you can test it without waiting.
//
//     let timer = Timer::new();
//     let nap = timer.sleep(Duration::from_secs(5));   // a future
//     timer.advance(Duration::from_secs(5));           // `nap` is ready now
//
// The rules, and each of them was a real bug in some runtime:
//
//   - The deadline of a `Sleep` counts from the call of `sleep`, not from the first
//     poll.
//   - A `Sleep` can be polled many times, by different tasks. It takes only one
//     place in the timer, and the waker of the last poll counts.
//   - When a pending `Sleep` is dropped, its place is freed. (Most timeouts never
//     fire. Without this, a server slowly fills its memory with old ones.)
//   - Tasks are woken in the order of their deadlines, and equal deadlines in the
//     order in which `sleep` was called.
//   - Don't hold a lock while you wake somebody. The woken task may use the timer
//     at once.
//
// YOUR TASK: write the methods, the two trait implementations and `timeout`. You
// may change all private fields. A `BTreeMap` with the key (deadline, number) is
// a good start.
//
// Check it:  cargo run -- check own_timer
// Stuck?     cargo run -- hint own_timer

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

#[derive(Default)]
struct State {
    now: Duration,
    next_number: u64,
    sleepers: BTreeMap<(Duration, u64), Waker>,
}

/// A clock that is moved by hand. Clones share the same clock.
#[derive(Clone, Default)]
pub struct Timer {
    state: Arc<Mutex<State>>,
}

impl Timer {
    /// A new clock starts at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// The time since the start.
    pub fn now(&self) -> Duration {
        self.state.lock().unwrap().now
    }

    /// Returns a future that is ready when `duration` has passed.
    pub fn sleep(&self, duration: Duration) -> Sleep {
        // TODO
        todo!("a Sleep that ends {duration:?} from now")
    }

    /// When does the next task want to be woken? `None` if nobody waits.
    pub fn next_deadline(&self) -> Option<Duration> {
        // TODO
        todo!("look at the first sleeper")
    }

    /// How many sleepers are waiting?
    pub fn waiting(&self) -> usize {
        self.state.lock().unwrap().sleepers.len()
    }

    /// Moves the clock and wakes all tasks whose deadline has come. Returns how
    /// many were woken.
    pub fn advance(&self, duration: Duration) -> usize {
        // TODO
        todo!("move the clock by {duration:?}")
    }
}

pub struct Sleep {
    timer: Timer,
    /// The deadline, and the number that makes the key unique.
    key: (Duration, u64),
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        // TODO
        let _ = cx;
        todo!("is it {:?} yet? It is {:?}", self.key.0, self.timer.now())
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        // TODO
    }
}

/// Runs `future`, but for `limit` at most. Returns `None` if the time is over. If
/// both are ready in the same poll, the result of the future wins.
pub async fn timeout<F: Future>(timer: &Timer, limit: Duration, future: F) -> Option<F::Output> {
    // TODO: std::future::poll_fn lets you write a small future as a closure
    let _ = (timer, future);
    todo!("wait for {limit:?} at most")
}
