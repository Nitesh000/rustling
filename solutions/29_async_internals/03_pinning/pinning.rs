// pinning: Please don't move (one possible solution)

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use pin_project_lite::pin_project;

pin_project! {
    pub struct Counted<F> {
        // The promise "will not move" is passed on to this field only. `polls` is
        // a plain number that nobody has pinned.
        #[pin]
        inner: F,
        polls: usize,
    }
}

impl<F: Future> Counted<F> {
    pub fn new(inner: F) -> Self {
        // Moving is still fine here. The promise starts with the first poll.
        Self { inner, polls: 0 }
    }
}

/// Returns the result of the inner future and the number of polls it took.
impl<F: Future> Future for Counted<F> {
    type Output = (F::Output, usize);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        *this.polls += 1;
        match this.inner.poll(cx) {
            Poll::Ready(value) => Poll::Ready((value, *this.polls)),
            Poll::Pending => Poll::Pending,
        }
    }
}
