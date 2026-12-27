// load_balancer: Capstone: load balancer (one possible solution)

pub mod pool;

use pool::{Lease, Pool};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

/// Connects to the backend that the pool picks. If it can't be reached within
/// `limit`, reports that to the pool and tries the next one, but no backend
/// twice. A success is reported as well. `None` if no backend is left.
pub async fn connect(pool: &Arc<Pool>, limit: Duration) -> Option<(TcpStream, Lease)> {
    let mut tried = Vec::new();
    while let Some(lease) = pool.pick(&tried) {
        let result = timeout(limit, TcpStream::connect(lease.addr())).await;
        let ok = matches!(result, Ok(Ok(_)));
        pool.report(lease.addr(), ok);
        if let Ok(Ok(stream)) = result {
            return Some((stream, lease));
        }
        tried.push(lease.addr());
    }
    None
}

/// Serves one client: copies bytes in both directions until both sides are
/// done. If there is no backend, the client's connection is closed.
pub async fn handle(mut client: TcpStream, pool: Arc<Pool>, limit: Duration) {
    // The lease lives as long as the copying: that is what `active` counts.
    let Some((mut backend, _lease)) = connect(&pool, limit).await else {
        return;
    };
    // It passes on the end of each direction by itself, so a client that sends
    // its request, closes its writing side and then reads gets its answer. An
    // error means that a side hung up. That happens all day, so we ignore it.
    let _ = copy_bidirectional(&mut client, &mut backend).await;
}

/// Accepts connections until `stop` is cancelled. Then it takes no new ones,
/// waits until the running ones have ended, and returns.
pub async fn serve(
    listener: TcpListener,
    pool: Arc<Pool>,
    limit: Duration,
    stop: CancellationToken,
) {
    let tracker = TaskTracker::new();
    loop {
        tokio::select! {
            () = stop.cancelled() => break,
            accepted = listener.accept() => match accepted {
                // Every client gets a task. The loop must never wait for one.
                Ok((client, _)) => {
                    tracker.spawn(handle(client, pool.clone(), limit));
                }
                // For example too many open files. That passes, so no `return`
                // here, and a short break so that the loop does not spin.
                Err(e) => {
                    eprintln!("accept: {e}");
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            },
        }
    }
    // Clients that arrive now are refused at once instead of left waiting.
    drop(listener);
    tracker.close();
    tracker.wait().await;
}

/// One round of health checks: tries to connect to every backend at the same
/// time, the ones that are down included, and reports the results. The real
/// program calls this every few seconds.
pub async fn check_all(pool: &Arc<Pool>, limit: Duration) {
    let mut checks = JoinSet::new();
    for addr in pool.addrs() {
        checks.spawn(async move { (addr, is_up(addr, limit).await) });
    }
    while let Some(Ok((addr, ok))) = checks.join_next().await {
        pool.report(addr, ok);
    }
}

async fn is_up(addr: SocketAddr, limit: Duration) -> bool {
    matches!(timeout(limit, TcpStream::connect(addr)).await, Ok(Ok(_)))
}
