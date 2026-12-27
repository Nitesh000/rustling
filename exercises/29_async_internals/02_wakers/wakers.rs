// wakers: The task that nobody woke
//
// Between two polls, a pending future does nothing at all. Nobody asks "ready
// now?" in a loop. The future gets a `Waker` with every poll. It has to store a
// clone where the other side finds it. When the event happens, the other side
// calls `wake()`, and the executor polls the task again.
//
// Forget one wake-up, and a task sleeps forever. No error, no load, no log.
//
// `signal()` makes a pair: `Wait` is a future that is ready as soon as somebody
// calls `Trigger::fire`. It works in every simple test. In production, some tasks
// hang. All of them have in common that they first waited in one task, for example
// inside `select!`, and later in a different one.
//
// YOUR TASK: find the reason, and repair it.
//
// Check it:  cargo run -- check wakers
// Stuck?     cargo run -- hint wakers

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

#[derive(Default)]
struct Shared {
    fired: bool,
    waker: Option<Waker>,
}

pub struct Trigger {
    shared: Arc<Mutex<Shared>>,
}

pub struct Wait {
    shared: Arc<Mutex<Shared>>,
}

pub fn signal() -> (Trigger, Wait) {
    let shared = Arc::new(Mutex::new(Shared::default()));
    (Trigger { shared: shared.clone() }, Wait { shared })
}

impl Trigger {
    pub fn fire(self) {
        let mut shared = self.shared.lock().unwrap();
        shared.fired = true;
        let waker = shared.waker.take();
        // Unlock first. The task may run at once and need the lock.
        drop(shared);
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl Future for Wait {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut shared = self.shared.lock().unwrap();
        if shared.fired {
            return Poll::Ready(());
        }
        if shared.waker.is_none() {
            shared.waker = Some(cx.waker().clone());
        }
        Poll::Pending
    }
}
