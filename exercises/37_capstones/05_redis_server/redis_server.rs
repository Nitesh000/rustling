// redis_server: Capstone: your own Redis server
//
// Redis is a server that keeps keys and values in memory. Its protocol, RESP,
// is simple enough to write by hand, and any Redis client can talk to the
// result. The tests use a real one, the crate `redis`.
//
// A command is an array of strings, and each string has its length in front:
//
//     *2\r\n $3\r\n GET\r\n $4\r\n name\r\n        (without the spaces)
//
// Replies have a type in the first byte:
//
//     +OK\r\n    -ERR message\r\n    :42\r\n    $3\r\nfoo\r\n    $-1\r\n (nil)
//     *2\r\n ... two more replies ...
//
// The program has three layers:
//
//     resp.rs            bytes to commands, replies to bytes
//     db.rs              the commands: SET, GET, INCR, RPUSH, ...
//     redis_server.rs    connections
//
// YOUR TASK: fill in every `todo!()`. Suggested order:
//
// 1. resp.rs: `Reply::write`, then `parse`. TCP delivers bytes in pieces of any
//    size: a command may arrive in ten parts, or ten commands in one part.
// 2. db.rs: first PING, SET, GET, DEL. Then expiry, numbers and lists.
// 3. `connection` and `serve` below.
//
// Check it:  cargo run -- check redis_server
// Stuck?     cargo run -- hint redis_server

pub mod db;
pub mod resp;

use db::Db;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};

/// Time since some fixed moment. Tests bring their own clock.
pub type Clock = Arc<dyn Fn() -> Duration + Send + Sync>;

/// Accepts connections for ever. Every client gets its own task, and all of
/// them share one database.
pub async fn serve(listener: TcpListener, db: Arc<Mutex<Db>>, clock: Clock) {
    todo!(
        "serve {listener:?} at {:?} with {} keys",
        clock(),
        db.lock().unwrap().len()
    )
}

/// Serves one client until it hangs up. A client that sends something that is
/// not RESP gets one error reply, and then the connection ends: nobody can say
/// where the next command would begin.
pub async fn connection(socket: TcpStream, db: &Mutex<Db>, clock: &Clock) -> io::Result<()> {
    todo!(
        "serve {socket:?} at {:?} with {} keys",
        clock(),
        db.lock().unwrap().len()
    )
}
