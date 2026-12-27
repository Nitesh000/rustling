// own_future: Are you ready?
//
// A future is a value with one method. Somebody (the executor) calls it to ask
// "are you ready?":
//
//     trait Future {
//         type Output;
//         fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
//     }
//
// The answer is `Poll::Ready(value)` or `Poll::Pending`. "Pending" means: not yet,
// and I'll call the waker in `cx` when it makes sense to ask again. A future that
// contains others passes `cx` on to them, and they take care of the waker.
//
// After `Ready` a future must not be polled again. Many panic if you do.
//
// (`Pin` is for futures that must not move in memory. Ours may move, so
// `self.get_mut()` gives a normal `&mut Self`. More about that in `pinning`.)
//
// YOUR TASK: write a `JoinAll` like the one in the crate `futures`. It waits for
// all jobs at once and returns the results in the order of the jobs.
//
// Check it:  cargo run -- check own_future
// Stuck?     cargo run -- hint own_future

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
        // TODO: poll the jobs, and keep the results until all are there.
        // `Slot::Done` is made for that.
        let _ = (Slot::<T>::Done, cx);
        todo!("poll {} jobs", slots.len())
    }
}
