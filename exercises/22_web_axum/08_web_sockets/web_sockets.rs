// web_sockets: A chat room
//
// With plain HTTP only the client can start a conversation. A WebSocket stays
// open, and both sides send whenever they want. It starts as a GET request
// that is "upgraded":
//
//     async fn connect(upgrade: WebSocketUpgrade) -> Response {
//         upgrade.on_upgrade(|socket| async move { ... })
//     }
//
// A chat must do two things at the same time: wait for messages of its own
// client, and pass on the messages of the others. `tokio::select!` waits for
// both. Between the clients sits a `tokio::sync::broadcast` channel: every
// receiver gets every message.
//
// A broadcast channel keeps only the newest messages. A client that reads too
// slowly gets `RecvError::Lagged(n)`: n messages were lost. That is not the
// end of the connection. `RecvError::Closed` is.
//
// YOUR TASK: write `chat`.
//   1. Subscribe to the room first, then send the text "welcome". In this
//      order nothing is lost that is said after the welcome.
//   2. Each text of the client goes to everybody as "<name>: <text>", also
//      back to the sender. Texts that are empty after `trim` are ignored.
//   3. Each message of the room goes to the client. After a lag, the client is
//      told "(missed n messages)" and the chat goes on.
//   4. The function ends when the client leaves: `recv()` gives `None`, an
//      error, or a `Message::Close`. Other kinds of messages are ignored.
//
// Check it:  cargo run -- check web_sockets
// Stuck?     cargo run -- hint web_sockets

use axum::Router;
use axum::extract::ws::{WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::get;
use tokio::sync::broadcast;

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
    let _ = (&mut socket, name, room);
    todo!("the chat")
}
