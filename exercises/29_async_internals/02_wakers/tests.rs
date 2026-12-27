use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use futures::FutureExt;
use tokio::time::timeout;
use wakers::{Wait, signal};

/// Counts how often a task is woken.
#[derive(Default)]
struct Counter(AtomicUsize);

impl Wake for Counter {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl Counter {
    fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

fn poll_with(wait: &mut Wait, task: &Arc<Counter>) -> Poll<()> {
    let waker = Waker::from(task.clone());
    Pin::new(wait).poll(&mut Context::from_waker(&waker))
}

#[test]
fn fired_before_the_first_poll() {
    let (trigger, mut wait) = signal();
    trigger.fire();
    assert_eq!(poll_with(&mut wait, &Arc::default()), Poll::Ready(()));
}

#[test]
fn a_waiting_task_is_woken_once() {
    let (trigger, mut wait) = signal();
    let task = Arc::new(Counter::default());
    assert_eq!(poll_with(&mut wait, &task), Poll::Pending);
    assert_eq!(poll_with(&mut wait, &task), Poll::Pending);
    assert_eq!(task.count(), 0, "nothing has happened, so don't wake anybody");
    trigger.fire();
    assert_eq!(task.count(), 1);
    assert_eq!(poll_with(&mut wait, &task), Poll::Ready(()));
}

#[test]
fn the_task_that_polled_last_is_woken() {
    let (trigger, mut wait) = signal();
    let (first, second) = (Arc::new(Counter::default()), Arc::new(Counter::default()));
    assert_eq!(poll_with(&mut wait, &first), Poll::Pending);
    assert_eq!(poll_with(&mut wait, &second), Poll::Pending);
    trigger.fire();
    assert_eq!(second.count(), 1, "the second task is waiting now, but nobody woke it");
}

#[tokio::test(start_paused = true)]
async fn a_future_can_move_to_another_task() {
    let (trigger, mut wait) = signal();
    assert_eq!((&mut wait).now_or_never(), None);
    let task = tokio::spawn(wait);
    // Let the new task run until it waits.
    tokio::task::yield_now().await;
    trigger.fire();
    let ended = timeout(Duration::from_secs(60), task).await;
    ended.expect("the signal was fired, but the task sleeps forever").unwrap();
}
