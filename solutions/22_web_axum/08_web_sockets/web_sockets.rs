// web_sockets: A chat room (one possible solution)

use axum::Router;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::get;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

pub type Room = broadcast::Sender<String>;

pub fn app(room: Room) -> Router {
    Router::new().route("/chat/{name}", get(connect)).with_state(room)
}

async fn connect(
    State(room): State<Room>,
    Path(name): Path<String>,
    upgrade: WebSocketUpgrade,
) -> Response {
    // Nobody types 64 KiB. Without a limit, a client may send up to 64 MiB.
    upgrade.max_message_size(64 * 1024).on_upgrade(move |socket| async move {
        // An error only means that this client is gone.
        let _ = chat(socket, &name, room).await;
    })
}

async fn chat(mut socket: WebSocket, name: &str, room: Room) -> Result<(), axum::Error> {
    let mut messages = room.subscribe();
    socket.send("welcome".into()).await?;

    loop {
        // Both `recv` functions are cancel safe: the one that loses the race
        // hasn't taken a message out yet, so nothing gets lost.
        tokio::select! {
            from_client = socket.recv() => match from_client {
                Some(Ok(Message::Text(text))) if !text.trim().is_empty() => {
                    // `send` fails only without receivers, and we are one.
                    let _ = room.send(format!("{name}: {text}"));
                }
                Some(Ok(Message::Close(_))) | None => return Ok(()),
                Some(Err(e)) => return Err(e),
                Some(Ok(_)) => {} // axum answers pings by itself
            },
            from_room = messages.recv() => match from_room {
                Ok(text) => socket.send(text.into()).await?,
                Err(RecvError::Lagged(n)) => socket.send(format!("(missed {n} messages)").into()).await?,
                Err(RecvError::Closed) => return Ok(()),
            },
        }
    }
}
