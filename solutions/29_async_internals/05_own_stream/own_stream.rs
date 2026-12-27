// own_stream: Lines from chunks (one possible solution)

use std::pin::Pin;
use std::task::{Context, Poll, ready};

use futures::Stream;

pub struct Lines<S> {
    chunks: S,
    /// Bytes that belong to no finished line yet.
    buffer: Vec<u8>,
    /// Has the inner stream ended?
    ended: bool,
}

impl<S> Lines<S> {
    pub fn new(chunks: S) -> Self {
        Self { chunks, buffer: Vec::new(), ended: false }
    }
}

impl<S: Stream<Item = Vec<u8>> + Unpin> Stream for Lines<S> {
    type Item = String;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<String>> {
        let this = self.get_mut();
        loop {
            // First use up what we have. One chunk can contain many lines, but we
            // can return only one of them at a time.
            if let Some(end) = this.buffer.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = this.buffer.drain(..=end).collect();
                // Convert whole lines, not chunks. No letter of UTF-8 contains the
                // byte of a line break, so a line never ends inside a letter.
                return Poll::Ready(Some(text(&line[..end])));
            }
            if this.ended {
                let rest = std::mem::take(&mut this.buffer);
                return Poll::Ready((!rest.is_empty()).then(|| text(&rest)));
            }
            // `ready!` returns `Pending` from this function if the inner stream is
            // pending. That is the only place where we may do so.
            match ready!(Pin::new(&mut this.chunks).poll_next(cx)) {
                Some(chunk) => this.buffer.extend(chunk),
                None => this.ended = true,
            }
        }
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
