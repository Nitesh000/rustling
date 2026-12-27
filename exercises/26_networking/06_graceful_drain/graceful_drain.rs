// graceful_drain: Stopping without dropping requests
//
// Servers are stopped all the time: for every new version, and when the cloud
// moves them. Clients shouldn't notice. When the signal comes, a good server
//
// 1. stops accepting new connections,
// 2. closes connections that are waiting for the next request,
// 3. finishes the requests that are already running,
// 4. and gives up on those after a while, or it would never stop.
//
// Useful tools: a `CancellationToken` tells many tasks to stop. A `JoinSet`
// owns its tasks, `join_next().await` waits for them, and dropping it or
// calling `shutdown().await` aborts the rest.
//
//     tokio::select! {
//         _ = token.cancelled() => return,
//         line = lines.next_line() => { ... }
//     }
//
// Each request is a line of text, and so is each answer. After the signal,
// this server returns at once. The program ends, and all running requests die.
//
// YOUR TASK: make `serve` stop as described above, and return how the open
// connections ended.
//
// Check it:  cargo run -- check graceful_drain
// Stuck?     cargo run -- hint graceful_drain

use std::io;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Default, PartialEq)]
pub struct Drained {
    /// Connections that were open at the signal and ended by themselves.
    pub finished: usize,
    /// Connections that were still busy after `grace` and were cut off.
    pub aborted: usize,
}

/// Serves until `stop` is cancelled. Running requests then get the time
/// `grace` to finish.
pub async fn serve<H, F>(listener: TcpListener, handler: H, stop: CancellationToken, grace: Duration) -> Drained
where
    H: Fn(String) -> F + Clone + Send + 'static,
    F: Future<Output = String> + Send + 'static,
{
    let _ = grace;
    loop {
        tokio::select! {
            _ = stop.cancelled() => return Drained::default(),
            accepted = listener.accept() => {
                if let Ok((stream, _)) = accepted {
                    tokio::spawn(connection(stream, handler.clone()));
                }
            }
        }
    }
}

async fn connection<H, F>(stream: TcpStream, handler: H) -> io::Result<()>
where
    H: Fn(String) -> F,
    F: Future<Output = String>,
{
    let (input, mut output) = stream.into_split();
    let mut lines = BufReader::new(input).lines();
    while let Some(line) = lines.next_line().await? {
        let answer = handler(line).await;
        output.write_all(format!("{answer}\n").as_bytes()).await?;
    }
    Ok(())
}
