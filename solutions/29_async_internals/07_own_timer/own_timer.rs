// own_timer: Build the clock of a runtime (one possible solution)

use std::collections::BTreeMap;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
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
        let mut state = self.state.lock().unwrap();
        // The number also keeps the order for equal deadlines.
        let key = (state.now + duration, state.next_number);
        state.next_number += 1;
        Sleep { timer: self.clone(), key }
    }

    /// When does the next task want to be woken? `None` if nobody waits.
    pub fn next_deadline(&self) -> Option<Duration> {
        let state = self.state.lock().unwrap();
        state.sleepers.first_key_value().map(|((deadline, _), _)| *deadline)
    }

    /// How many sleepers are waiting?
    pub fn waiting(&self) -> usize {
        self.state.lock().unwrap().sleepers.len()
    }

    /// Moves the clock and wakes all tasks whose deadline has come. Returns how
    /// many were woken.
    pub fn advance(&self, duration: Duration) -> usize {
        let mut due = Vec::new();
        {
            let mut state = self.state.lock().unwrap();
            state.now += duration;
            let now = state.now;
            // The map is sorted, so we stop at the first sleeper that has to wait
            // longer. A million others cost nothing.
            while let Some(first) = state.sleepers.first_entry()
                && first.key().0 <= now
            {
                due.push(first.remove());
            }
        }
        // The lock is free again. A waker may run any code, also code that calls
        // this timer.
        let woken = due.len();
        due.into_iter().for_each(Waker::wake);
        woken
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
        let mut state = self.timer.state.lock().unwrap();
        if state.now >= self.key.0 {
            return Poll::Ready(());
        }
        // The key stays the same, so a second poll replaces the old waker.
        state.sleepers.insert(self.key, cx.waker().clone());
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        // Does nothing if we were never polled or have been woken already.
        self.timer.state.lock().unwrap().sleepers.remove(&self.key);
    }
}

/// Runs `future`, but for `limit` at most. Returns `None` if the time is over. If
/// both are ready in the same poll, the result of the future wins.
pub async fn timeout<F: Future>(timer: &Timer, limit: Duration, future: F) -> Option<F::Output> {
    let mut future = pin!(future);
    let mut sleep = pin!(timer.sleep(limit));
    poll_fn(|cx| {
        // The future comes first, so a result in the last moment still counts.
        if let Poll::Ready(value) = future.as_mut().poll(cx) {
            return Poll::Ready(Some(value));
        }
        sleep.as_mut().poll(cx).map(|()| None)
    })
    .await
    // `sleep` is dropped here and gives its place in the timer back.
}
