use std::io::ErrorKind;
use std::time::Duration;

use cancel_safety::{FrameReader, MAX_FRAME, receive};
use futures::FutureExt;
use tokio::io::{AsyncWriteExt, duplex};
use tokio::time::sleep;

fn frames(messages: &[&str]) -> Vec<u8> {
    let frame = |m: &&str| [&(m.len() as u32).to_be_bytes(), m.as_bytes()].concat();
    messages.iter().flat_map(frame).collect()
}

const MESSAGES: [&str; 4] = ["hello", "", "how are you?", "Grüße"];

#[tokio::test(start_paused = true)]
async fn a_fast_connection() {
    let bytes = frames(&MESSAGES);
    let (messages, _) = receive(&bytes[..], Duration::from_millis(100)).await.unwrap();
    assert_eq!(messages, MESSAGES);
}

#[tokio::test(start_paused = true)]
async fn a_slow_connection() {
    // Pieces of every size, each 70 ms after the one before. The heartbeats come
    // every 100 ms, so they interrupt headers and texts at every position.
    for piece in 1..12 {
        let (mut client, server) = duplex(1024);
        let sender = tokio::spawn(async move {
            for bytes in frames(&MESSAGES).chunks(piece) {
                client.write_all(bytes).await.expect("the receiver has given up");
                sleep(Duration::from_millis(70)).await;
            }
        });
        let (messages, beats) = receive(server, Duration::from_millis(100))
            .await
            .unwrap_or_else(|e| panic!("in pieces of {piece} bytes, an error: {e}"));
        assert_eq!(messages, MESSAGES, "in pieces of {piece} bytes");
        let pieces = frames(&MESSAGES).len().div_ceil(piece);
        assert!(beats + 1 >= pieces * 70 / 100, "only {beats} heartbeats");
        sender.await.unwrap();
    }
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_call_loses_nothing() {
    let (mut client, server) = duplex(1024);
    let mut reader = FrameReader::new(server);
    for byte in frames(&["ab"]) {
        // Starts to read, and is dropped immediately.
        assert!(reader.next().now_or_never().is_none());
        client.write_all(&[byte]).await.unwrap();
    }
    assert_eq!(reader.next().now_or_never().unwrap().unwrap().as_deref(), Some("ab"));
}

#[tokio::test(start_paused = true)]
async fn the_end_between_two_frames_is_fine() {
    let bytes = frames(&["one"]);
    let mut reader = FrameReader::new(&bytes[..]);
    assert_eq!(reader.next().await.unwrap().as_deref(), Some("one"));
    assert_eq!(reader.next().await.unwrap(), None);
    assert_eq!(reader.next().await.unwrap(), None);
}

#[tokio::test(start_paused = true)]
async fn the_end_inside_a_frame_is_an_error() {
    let bytes = frames(&["one"]);
    for length in 1..bytes.len() {
        let result = FrameReader::new(&bytes[..length]).next().await;
        let error = result.expect_err(&format!("only {length} of {} bytes came", bytes.len()));
        assert_eq!(error.kind(), ErrorKind::UnexpectedEof);
    }
}

#[tokio::test(start_paused = true)]
async fn bad_frames_are_refused() {
    let longest = "x".repeat(MAX_FRAME);
    let bytes = frames(&[&longest]);
    assert_eq!(FrameReader::new(&bytes[..]).next().await.unwrap(), Some(longest));

    // Only the header arrives. Waiting for the rest would be a mistake.
    let (mut client, server) = duplex(1024);
    client.write_u32(MAX_FRAME as u32 + 1).await.unwrap();
    let result = FrameReader::new(server).next().now_or_never();
    let error = result.expect("the length is wrong, so don't wait for the text").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);

    let error = FrameReader::new(&[0, 0, 0, 1, 0xff][..]).next().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData, "0xff is not UTF-8");
}
