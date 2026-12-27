// redis_server: Capstone: your own Redis server (one possible solution)

pub mod db;
pub mod resp;

use bytes::BytesMut;
use db::Db;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Time since some fixed moment. Tests bring their own clock.
pub type Clock = Arc<dyn Fn() -> Duration + Send + Sync>;

/// Accepts connections for ever. Every client gets its own task, and all of
/// them share one database.
pub async fn serve(listener: TcpListener, db: Arc<Mutex<Db>>, clock: Clock) {
    loop {
        match listener.accept().await {
            Ok((socket, _)) => {
                let (db, clock) = (db.clone(), clock.clone());
                // A client that hangs up in the middle is no problem of ours.
                tokio::spawn(async move { connection(socket, &db, &clock).await.ok() });
            }
            Err(e) => {
                eprintln!("accept: {e}");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }
}

/// Serves one client until it hangs up. A client that sends something that is
/// not RESP gets one error reply, and then the connection ends: nobody can say
/// where the next command would begin.
pub async fn connection(mut socket: TcpStream, db: &Mutex<Db>, clock: &Clock) -> io::Result<()> {
    let mut input = BytesMut::new();
    let mut output = Vec::new();
    loop {
        // Everything that is complete. The replies go out together: with
        // pipelining that is one system call instead of thousands.
        loop {
            match resp::parse(&mut input) {
                Ok(Some(args)) => {
                    let reply = db.lock().unwrap().execute(clock(), &args);
                    reply.write(&mut output);
                }
                Ok(None) => break,
                Err(e) => {
                    resp::Reply::Error(format!("ERR Protocol error: {}", e.0)).write(&mut output);
                    socket.write_all(&output).await?;
                    return socket.shutdown().await;
                }
            }
        }
        socket.write_all(&output).await?;
        output.clear();
        if socket.read_buf(&mut input).await? == 0 {
            return Ok(());
        }
    }
}
