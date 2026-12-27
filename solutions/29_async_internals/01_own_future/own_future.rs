// own_future: Are you ready? (one possible solution)

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A boxed future. The box is pinned, so `job.as_mut().poll(cx)` works.
pub type Job<T> = Pin<Box<dyn Future<Output = T> + Send>>;

enum Slot<T> {
    Running(Job<T>),
    Done(T),
}

pub struct JoinAll<T> {
    slots: Vec<Slot<T>>,
}

pub fn join_all<T>(jobs: Vec<Job<T>>) -> JoinAll<T> {
    JoinAll { slots: jobs.into_iter().map(Slot::Running).collect() }
}

impl<T: Unpin> Future for JoinAll<T> {
    type Output = Vec<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let slots = &mut self.get_mut().slots;
        let mut all_done = true;
        for slot in slots.iter_mut() {
            // A job that is done must not be polled again, so only look at the
            // running ones.
            if let Slot::Running(job) = slot {
                match job.as_mut().poll(cx) {
                    Poll::Ready(value) => *slot = Slot::Done(value),
                    // No early return here! The jobs after this one need their
                    // poll as well, or they would never start.
                    Poll::Pending => all_done = false,
                }
            }
        }
        if !all_done {
            // Every pending job got `cx` and has stored the waker. We can rely on
            // being asked again.
            return Poll::Pending;
        }

        let values = std::mem::take(slots).into_iter().map(|slot| match slot {
            Slot::Done(value) => value,
            Slot::Running(_) => unreachable!("all jobs are done"),
        });
        Poll::Ready(values.collect())
    }
}
