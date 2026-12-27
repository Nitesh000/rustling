// own_stream: Lines from chunks
//
// The network delivers bytes in chunks, and the borders of the chunks mean
// nothing: a chunk can hold three lines, or half a letter. Most protocols need an
// adapter that makes whole messages of it. Ours makes lines.
//
// A `Stream` is a future that is ready many times:
//
//     fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Item>>
//
//   - `Ready(Some(item))`  here is the next item
//   - `Ready(None)`        the end
//   - `Pending`            not yet, and somebody has stored the waker
//
// The last point is where most hand-written streams go wrong. YOU may return
// `Pending` only if the inner stream has just returned `Pending`. If it gave you
// a chunk without a full line, nobody has stored the waker. Ask it again.
//
// YOUR TASK: write `poll_next`.
//
//   - A line ends with `\n`, and the `\n` is not part of the item.
//   - Text after the last `\n` is an item, too, if there is any.
//   - Bytes that aren't valid UTF-8 are replaced (`String::from_utf8_lossy`). But a
//     letter that is cut in two by a chunk border is valid!
//   - After the inner stream has returned `None`, never poll it again.
//
// Check it:  cargo run -- check own_stream
// Stuck?     cargo run -- hint own_stream

use std::pin::Pin;
use std::task::{Context, Poll};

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
        // TODO
        let _ = (Pin::new(&mut this.chunks).poll_next(cx), this.ended);
        todo!("find a line in {:?}, or get more chunks", this.buffer)
    }
}
