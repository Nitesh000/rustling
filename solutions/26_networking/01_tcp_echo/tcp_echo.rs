// tcp_echo: A server that survives its clients (one possible solution)

use std::io;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Serves clients until accepting fails.
pub async fn serve(listener: TcpListener) -> io::Result<()> {
    loop {
        let (stream, addr) = listener.accept().await?;
        // One task per client. Its error stays in the task: with `?` here, one
        // broken connection would stop the server for everybody.
        tokio::spawn(async move {
            if let Err(e) = echo(stream).await {
                eprintln!("connection to {addr} failed: {e}");
            }
        });
    }
}

// `tokio::io::copy` with the two halves of the stream does the same.
async fn echo(mut stream: TcpStream) -> io::Result<()> {
    let mut buf = [0; 4096];
    loop {
        let n = stream.read(&mut buf).await?;
        if n == 0 {
            return Ok(()); // without this, the loop would spin forever
        }
        stream.write_all(&buf[..n]).await?;
    }
}
