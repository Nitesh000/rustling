use std::collections::VecDeque;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use futures::{Stream, StreamExt};
use own_stream::Lines;

/// Gives its chunks one by one. `None` stands for a pause: the stream is pending
/// once. Panics if it is polled after the end.
struct Network {
    script: VecDeque<Option<Vec<u8>>>,
    ended: bool,
    polls: Arc<AtomicUsize>,
}

fn network(script: &[Option<&[u8]>]) -> Network {
    let script = script.iter().map(|step| step.map(<[u8]>::to_vec)).collect();
    Network { script, ended: false, polls: Arc::default() }
}

impl Stream for Network {
    type Item = Vec<u8>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Vec<u8>>> {
        self.polls.fetch_add(1, Ordering::Relaxed);
        assert!(!self.ended, "the inner stream was polled after its end");
        match self.script.pop_front() {
            Some(Some(chunk)) => Poll::Ready(Some(chunk)),
            Some(None) => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            None => {
                self.ended = true;
                Poll::Ready(None)
            }
        }
    }
}

async fn lines(script: &[Option<&[u8]>]) -> Vec<String> {
    // The clock of the tests is paused: if all tasks sleep, this fires at once.
    let all = Lines::new(network(script)).collect();
    tokio::time::timeout(Duration::from_secs(60), all).await.expect(
        "the stream hangs. It returned `Pending`, but the inner stream was not pending, \
         so nobody will wake the task",
    )
}

#[tokio::test(start_paused = true)]
async fn one_line_in_each_chunk() {
    assert_eq!(lines(&[Some(b"one\n"), Some(b"two\n")]).await, ["one", "two"]);
}

#[tokio::test(start_paused = true)]
async fn many_lines_in_one_chunk() {
    assert_eq!(lines(&[Some(b"one\ntwo\nthree\n")]).await, ["one", "two", "three"]);
}

#[tokio::test(start_paused = true)]
async fn a_line_in_many_chunks() {
    let script: [Option<&[u8]>; 5] =
        [Some(b"o"), Some(b""), Some(b"n"), Some(b"e\ntw"), Some(b"o\n")];
    assert_eq!(lines(&script).await, ["one", "two"]);
}

#[tokio::test(start_paused = true)]
async fn pauses_of_the_network() {
    let script: [Option<&[u8]>; 6] = [None, Some(b"on"), None, None, Some(b"e\ntwo"), None];
    assert_eq!(lines(&script).await, ["one", "two"]);
}

#[tokio::test(start_paused = true)]
async fn the_end_of_the_text() {
    assert_eq!(lines(&[]).await, [""; 0], "no bytes, no lines");
    assert_eq!(lines(&[Some(b"a\nb")]).await, ["a", "b"], "the last line has no line break");
    assert_eq!(lines(&[Some(b"a\n")]).await, ["a"], "nothing follows the last line break");
    assert_eq!(lines(&[Some(b"a\n\nb\n")]).await, ["a", "", "b"], "an empty line is a line");
}

#[tokio::test(start_paused = true)]
async fn letters_may_be_cut_in_two() {
    let bytes = "Zürich\n".as_bytes();
    assert_eq!(lines(&[Some(&bytes[..2]), Some(&bytes[2..])]).await, ["Zürich"]);
    assert_eq!(lines(&[Some(b"a\xffb\n")]).await, ["a\u{fffd}b"], "invalid bytes are replaced");
}

#[test]
fn asks_for_no_more_than_needed() {
    let source = network(&[Some(b"one\ntwo\n"), None, Some(b"three\n")]);
    let polls = source.polls.clone();
    let mut lines = Lines::new(source);
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(lines.poll_next_unpin(&mut cx), Poll::Ready(Some("one".to_string())));
    assert_eq!(lines.poll_next_unpin(&mut cx), Poll::Ready(Some("two".to_string())));
    assert_eq!(polls.load(Ordering::Relaxed), 1, "both lines were in the first chunk");
    assert_eq!(lines.poll_next_unpin(&mut cx), Poll::Pending);
    assert_eq!(lines.poll_next_unpin(&mut cx), Poll::Ready(Some("three".to_string())));
    assert_eq!(lines.poll_next_unpin(&mut cx), Poll::Ready(None));
    assert_eq!(lines.poll_next_unpin(&mut cx), Poll::Ready(None), "the end stays the end");
}
