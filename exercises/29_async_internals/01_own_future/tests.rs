use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use own_future::{Job, join_all};
use tokio::time::{Instant, sleep};

/// Is ready at the poll with this number, and panics if it is polled after that.
struct ReadyAt {
    poll: usize,
    value: char,
    polls: Arc<AtomicUsize>,
}

impl Future for ReadyAt {
    type Output = char;

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<char> {
        let n = self.polls.fetch_add(1, Ordering::Relaxed) + 1;
        assert!(n <= self.poll, "job '{}' was polled again after it was ready", self.value);
        if n == self.poll { Poll::Ready(self.value) } else { Poll::Pending }
    }
}

fn job(poll: usize, value: char) -> (Job<char>, Arc<AtomicUsize>) {
    let polls = Arc::new(AtomicUsize::new(0));
    (Box::pin(ReadyAt { poll, value, polls: polls.clone() }), polls)
}

#[test]
fn no_jobs_are_ready_at_once() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut all = join_all(Vec::<Job<char>>::new());
    assert_eq!(Pin::new(&mut all).poll(&mut cx), Poll::Ready(vec![]));
}

#[test]
fn one_poll_reaches_every_job() {
    let mut cx = Context::from_waker(Waker::noop());
    let ((a, a_polls), (b, b_polls)) = (job(2, 'a'), job(2, 'b'));
    let mut all = join_all(vec![a, b]);
    assert_eq!(a_polls.load(Ordering::Relaxed), 0, "nothing runs before the first poll");
    assert_eq!(Pin::new(&mut all).poll(&mut cx), Poll::Pending);
    assert_eq!(a_polls.load(Ordering::Relaxed), 1);
    assert_eq!(
        b_polls.load(Ordering::Relaxed),
        1,
        "the first job is pending, but the second one wants to start, too"
    );
}

#[test]
fn waits_for_the_last_and_keeps_the_order() {
    let mut cx = Context::from_waker(Waker::noop());
    let jobs = [(3, 'a'), (1, 'b'), (2, 'c')].map(|(poll, value)| job(poll, value).0);
    let mut all = join_all(jobs.into());
    assert_eq!(Pin::new(&mut all).poll(&mut cx), Poll::Pending);
    assert_eq!(Pin::new(&mut all).poll(&mut cx), Poll::Pending);
    assert_eq!(Pin::new(&mut all).poll(&mut cx), Poll::Ready(vec!['a', 'b', 'c']));
}

#[tokio::test(start_paused = true)]
async fn works_with_a_real_runtime() {
    let start = Instant::now();
    let jobs = [30u64, 10, 20].map(|ms| -> Job<u64> {
        Box::pin(async move {
            sleep(Duration::from_millis(ms)).await;
            ms
        })
    });
    assert_eq!(join_all(jobs.into()).await, [30, 10, 20]);
    assert!(start.elapsed() < Duration::from_millis(35), "the jobs should wait side by side");
}
