use std::time::Duration;

use futures::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::tungstenite::{Bytes, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
use web_sockets::{Room, app};

type Client = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Starts a server on a free port. The room remembers `capacity` messages.
async fn serve(capacity: usize) -> (String, Room) {
    let room = broadcast::channel(capacity).0;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let app = app(room.clone());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (address, room)
}

async fn next(client: &mut Client) -> String {
    let message = tokio::time::timeout(Duration::from_secs(5), client.next()).await;
    match message.expect("no message for five seconds") {
        Some(Ok(message)) => message.to_text().unwrap().to_string(),
        other => panic!("expected a message, but the server hung up: {other:?}"),
    }
}

async fn join(address: &str, name: &str) -> Client {
    let (mut client, _) = connect_async(format!("ws://{address}/chat/{name}")).await.unwrap();
    assert_eq!(next(&mut client).await, "welcome", "the first message");
    client
}

#[tokio::test]
async fn everybody_hears_everybody() {
    let (address, _room) = serve(16).await;
    let mut ada = join(&address, "Ada").await;
    let mut bob = join(&address, "Bob").await;

    ada.send("hello".into()).await.unwrap();
    assert_eq!(next(&mut bob).await, "Ada: hello");
    assert_eq!(next(&mut ada).await, "Ada: hello", "the sender gets it back too");

    bob.send("hi Ada".into()).await.unwrap();
    assert_eq!(next(&mut ada).await, "Bob: hi Ada");
}

#[tokio::test]
async fn blank_texts_and_other_messages_are_ignored() {
    let (address, _room) = serve(16).await;
    let mut ada = join(&address, "Ada").await;
    ada.send("   ".into()).await.unwrap();
    ada.send(Message::Binary(Bytes::from_static(&[1, 2, 3]))).await.unwrap();
    ada.send("still here".into()).await.unwrap();
    assert_eq!(next(&mut ada).await, "Ada: still here");
}

#[tokio::test]
async fn a_client_that_leaves_is_forgotten() {
    let (address, room) = serve(16).await;
    let mut ada = join(&address, "Ada").await;
    let mut bob = join(&address, "Bob").await;
    assert_eq!(room.receiver_count(), 2);

    ada.close(None).await.unwrap();
    while let Some(Ok(_)) = ada.next().await {} // until the server has said goodbye
    let gone = async {
        while room.receiver_count() != 1 {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(Duration::from_secs(5), gone)
        .await
        .expect("Ada left, so her task must end");

    bob.send("anybody?".into()).await.unwrap();
    assert_eq!(next(&mut bob).await, "Bob: anybody?", "Bob can go on");
}

#[tokio::test] // one thread: the server can't run between our sends
async fn a_slow_client_misses_messages_but_stays() {
    let (address, room) = serve(2).await;
    let mut ada = join(&address, "Ada").await;
    for i in 1..=5 {
        room.send(format!("news {i}")).unwrap();
    }
    assert_eq!(next(&mut ada).await, "(missed 3 messages)", "the room keeps 2 of 5 messages");
    assert_eq!(next(&mut ada).await, "news 4");
    assert_eq!(next(&mut ada).await, "news 5");
}
