use std::io::ErrorKind;

use bytes::{Bytes, BytesMut};
use framing::{FrameCodec, MAX_FRAME};
use futures::{SinkExt, StreamExt};
use tokio_util::codec::{Decoder, Encoder, Framed};

const TWO: &[u8] = b"\0\0\0\x05hello\0\0\0\x02hi";

#[test]
fn encodes_length_and_message() {
    let mut out = BytesMut::new();
    FrameCodec.encode(Bytes::from("hello"), &mut out).unwrap();
    FrameCodec.encode(Bytes::from("hi"), &mut out).unwrap();
    assert_eq!(&out[..], TWO, "the second message goes behind the first");
}

#[test]
fn decodes_one_message_at_a_time() {
    let mut buf = BytesMut::from(TWO);
    assert_eq!(FrameCodec.decode(&mut buf).unwrap().as_deref(), Some(&b"hello"[..]));
    assert_eq!(FrameCodec.decode(&mut buf).unwrap().as_deref(), Some(&b"hi"[..]));
    assert_eq!(FrameCodec.decode(&mut buf).unwrap(), None);
    assert!(buf.is_empty());
}

#[test]
fn works_when_every_byte_arrives_alone() {
    let (mut codec, mut buf, mut got) = (FrameCodec, BytesMut::new(), vec![]);
    for (i, byte) in TWO.iter().enumerate() {
        buf.extend_from_slice(&[*byte]);
        match codec.decode(&mut buf) {
            Ok(m) => got.extend(m.map(|m| (i, m))),
            Err(e) => panic!("error after byte {i}: {e}. Were bytes of an incomplete message removed?"),
        }
    }
    assert_eq!(got, [(8, Bytes::from("hello")), (14, Bytes::from("hi"))], "(index of the last byte, message)");
}

#[test]
fn an_empty_message_is_a_message() {
    let mut buf = BytesMut::from(&[0, 0, 0, 0][..]);
    assert_eq!(FrameCodec.decode(&mut buf).unwrap(), Some(Bytes::new()));
}

#[test]
fn the_limit_itself_is_allowed() {
    let mut buf = BytesMut::new();
    let message = Bytes::from(vec![7; MAX_FRAME]);
    FrameCodec.encode(message.clone(), &mut buf).unwrap();
    assert_eq!(FrameCodec.decode(&mut buf).unwrap(), Some(message));
}

#[test]
fn a_huge_length_is_refused_at_once() {
    for len in [MAX_FRAME as u32 + 1, u32::MAX] {
        let mut buf = BytesMut::from(&len.to_be_bytes()[..]);
        let e = FrameCodec.decode(&mut buf).expect_err("don't wait for a message that is too long");
        assert_eq!(e.kind(), ErrorKind::InvalidData);
        assert!(buf.capacity() < 1_000_000, "a stranger made us reserve {} bytes", buf.capacity());
    }
}

#[test]
fn long_messages_are_not_sent() {
    let mut out = BytesMut::new();
    let e = FrameCodec.encode(Bytes::from(vec![0; MAX_FRAME + 1]), &mut out).unwrap_err();
    assert_eq!(e.kind(), ErrorKind::InvalidInput);
    assert!(out.is_empty(), "the other side can't recover from half a message");
}

#[tokio::test]
async fn framed_does_the_rest() {
    let (a, b) = tokio::io::duplex(7); // at most 7 bytes are on their way
    let sender = tokio::spawn(async move {
        let mut a = Framed::new(a, FrameCodec);
        for i in 0..20_usize {
            a.send(Bytes::from(vec![i as u8; i * 10])).await.unwrap();
        }
    });
    let got: Vec<usize> = Framed::new(b, FrameCodec).map(|m| m.unwrap().len()).collect().await;
    sender.await.unwrap();
    assert_eq!(got, (0..20).map(|i| i * 10).collect::<Vec<_>>());
}
