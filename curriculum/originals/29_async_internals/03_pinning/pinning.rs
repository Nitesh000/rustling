// pinning: Please don't move
//
// An `async` block can keep references to its own variables across an `.await`.
// If you moved such a future to another place in memory, those references would
// point to the old place. Therefore `poll` takes `Pin<&mut Self>`: a promise that
// the future will not move any more.
//
// The promise has a price. From a pinned struct you don't get a `&mut` to its
// fields, unless the struct is `Unpin` ("I don't mind being moved"). For the field
// with the inner future you need a `Pin<&mut F>`. The crate `pin-project-lite`
// makes both safely:
//
//     pin_project! {
//         pub struct Wrapper<F> {
//             #[pin]
//             inner: F,       // project() gives Pin<&mut F>
//             name: String,   // project() gives &mut String
//         }
//     }
//
//     let this = self.project();
//     this.inner.poll(cx)
//
// `Counted` wraps any future and counts how often it is polled. That is useful to
// find futures that are woken for no reason.
//
// YOUR TASK: make it compile and work. `F: Unpin` is not a solution, because then
// it would refuse `async` blocks. Neither is a `Box` for every future.
//
// Check it:  cargo run -- check pinning
// Stuck?     cargo run -- hint pinning

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Counted<F> {
    inner: F,
    polls: usize,
}

impl<F: Future> Counted<F> {
    pub fn new(inner: F) -> Self {
        Self { inner, polls: 0 }
    }
}

/// Returns the result of the inner future and the number of polls it took.
impl<F: Future> Future for Counted<F> {
    type Output = (F::Output, usize);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.polls += 1;
        match self.inner.poll(cx) {
            Poll::Ready(value) => Poll::Ready((value, self.polls)),
            Poll::Pending => Poll::Pending,
        }
    }
}
