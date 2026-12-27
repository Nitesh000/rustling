use std::net::SocketAddr;
use std::time::Duration;

use tcp_echo::serve;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

async fn start() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(serve(listener));
    addr
}

/// Sends `text` and waits for the same text.
async fn round(stream: &mut TcpStream, text: &str, why: &str) {
    stream.write_all(text.as_bytes()).await.unwrap_or_else(|e| panic!("{why} ({e})"));
    let mut buf = vec![0; text.len()];
    match timeout(Duration::from_secs(5), stream.read_exact(&mut buf)).await {
        Err(_) => panic!("no answer after 5 seconds: {why}"),
        Ok(Err(e)) => panic!("{why} ({e})"),
        Ok(Ok(_)) => assert_eq!(buf, text.as_bytes()),
    }
}

#[tokio::test]
async fn a_conversation_has_many_rounds() {
    let mut c = TcpStream::connect(start().await).await.unwrap();
    for text in ["hello", "are you", "still there?"] {
        round(&mut c, text, "the server must keep reading until the client has finished").await;
    }
}

#[tokio::test]
async fn a_silent_client_blocks_nobody() {
    let addr = start().await;
    let _silent = TcpStream::connect(addr).await.unwrap();
    let mut c = TcpStream::connect(addr).await.unwrap();
    round(&mut c, "hello", "another client, who says nothing, blocks the server").await;
}

#[tokio::test]
async fn large_data_comes_back_complete() {
    let c = TcpStream::connect(start().await).await.unwrap();
    let data: Vec<u8> = (0..3_000_000_u32).map(|i| (i % 251) as u8).collect();
    let (mut rx, mut tx) = c.into_split();
    let sent = data.clone();
    let sender = tokio::spawn(async move {
        // The server may hang up too early. The comparison below reports it.
        let _ = tx.write_all(&sent).await;
        let _ = tx.shutdown().await;
    });
    let mut got = Vec::new();
    let end = timeout(Duration::from_secs(20), rx.read_to_end(&mut got)).await;
    assert!(end.is_ok(), "the client has finished, so the server must close the connection too");
    sender.abort();
    assert!(got == data, "sent {} bytes, got {} back", data.len(), got.len());
}

#[tokio::test]
async fn a_broken_connection_does_not_stop_the_server() {
    let addr = start().await;
    for _ in 0..3 {
        let mut c = TcpStream::connect(addr).await.unwrap();
        c.write_all(b"bye").await.unwrap();
        c.set_zero_linger().unwrap(); // dropping it now resets the connection
        drop(c);
    }
    let mut c = TcpStream::connect(addr).await.expect("the server is gone, because a client disappeared");
    round(&mut c, "hello", "the server is gone, because a client disappeared").await;
}
