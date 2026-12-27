// tcp_echo: A server that survives its clients
//
// TCP is a stream of bytes in both directions, not a list of messages:
//
// - `read` returns as soon as *some* bytes are there. They may be less than
//   the other side has sent, or more than one message.
// - `read` returns 0 when the other side has finished sending.
// - `write` may take only a part of your bytes. `write_all` repeats until
//   everything is sent.
//
// And a server has many clients. Some are slow, some disappear, and none of
// them may disturb the others.
//
// YOUR TASK: this echo server sends back what it gets. It passed the
// developer's test, one client that says "hello". Make it a real server: it
// echoes everything until the client has finished, for many clients at once,
// and a broken connection ends only that connection.
//
// Check it:  cargo run -- check tcp_echo
// Stuck?     cargo run -- hint tcp_echo

use std::io;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Serves clients until accepting fails.
pub async fn serve(listener: TcpListener) -> io::Result<()> {
    loop {
        let (stream, _addr) = listener.accept().await?;
        echo(stream).await?;
    }
}

async fn echo(mut stream: TcpStream) -> io::Result<()> {
    let mut buf = [0; 4096];
    let n = stream.read(&mut buf).await?;
    let _sent = stream.write(&buf[..n]).await?;
    Ok(())
}
