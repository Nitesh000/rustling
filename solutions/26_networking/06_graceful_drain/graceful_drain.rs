// graceful_drain: Stopping without dropping requests (one possible solution)

use std::io;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::timeout;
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
    let mut open = JoinSet::new();
    loop {
        tokio::select! {
            _ = stop.cancelled() => break,
            // Forget connections that have ended. Otherwise the set grows as
            // long as the server runs.
            Some(_) = open.join_next() => {}
            accepted = listener.accept() => {
                if let Ok((stream, _)) = accepted {
                    open.spawn(connection(stream, handler.clone(), stop.clone()));
                }
            }
        }
    }
    // Closes the port. New clients get an error at once and can try another
    // server, instead of waiting for one that never answers.
    drop(listener);

    // Connections that ended just before the signal don't count.
    while open.try_join_next().is_some() {}
    let total = open.len();
    // One time limit for all of them together, not one for each.
    let _ = timeout(grace, async { while open.join_next().await.is_some() {} }).await;
    let aborted = open.len();
    open.shutdown().await;
    Drained { finished: total - aborted, aborted }
}

async fn connection<H, F>(stream: TcpStream, handler: H, stop: CancellationToken) -> io::Result<()>
where
    H: Fn(String) -> F,
    F: Future<Output = String>,
{
    let (input, mut output) = stream.into_split();
    let mut lines = BufReader::new(input).lines();
    loop {
        // Only the waiting for a new request can be interrupted. With the
        // handler inside this `select!`, the signal would drop its work.
        let line = tokio::select! {
            biased;
            _ = stop.cancelled() => return Ok(()),
            line = lines.next_line() => line?,
        };
        let Some(line) = line else { return Ok(()) };
        let answer = handler(line).await;
        output.write_all(format!("{answer}\n").as_bytes()).await?;
    }
}
