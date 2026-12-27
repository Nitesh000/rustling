// wakers: The task that nobody woke (one possible solution)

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
        // Only the waker of the LAST poll counts. The future may have moved to
        // another task since then, and an old waker wakes the old task.
        //
        // `will_wake` just saves a clone when it is still the same task.
        match &mut shared.waker {
            Some(waker) if waker.will_wake(cx.waker()) => {}
            waker => *waker = Some(cx.waker().clone()),
        }
        Poll::Pending
    }
}
