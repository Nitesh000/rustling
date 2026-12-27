// load_balancer: Capstone: load balancer
//
// A load balancer stands in front of several servers ("backends"). It accepts
// connections and passes each one on to a backend that is healthy and has the
// least to do. It works on the level of TCP: it copies bytes and doesn't care
// whether they are HTTP, SQL or something else.
//
//     client ---> load balancer ---> backend 1    12 connections
//                               ---> backend 2     9 connections   <- next
//                               -x-> backend 3    down
//
// The program has two layers:
//
//     pool.rs            who is healthy, who is next: no network, easy to test
//     load_balancer.rs   sockets, timeouts, tasks
//
// YOUR TASK: fill in every `todo!()`. Suggested order:
//
// 1. pool.rs: `pick` and the `Drop` of `Lease`, then `report`.
// 2. `connect`: finds a backend that really answers.
// 3. `handle` and `serve`: now it is a working proxy.
// 4. `check_all`: finds out when a dead backend is back.
//
// Check it:  cargo run -- check load_balancer
// Stuck?     cargo run -- hint load_balancer

pub mod pool;

use pool::{Lease, Pool};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio_util::sync::CancellationToken;

/// Connects to the backend that the pool picks. If it can't be reached within
/// `limit`, reports that to the pool and tries the next one, but no backend
/// twice. A success is reported as well. `None` if no backend is left.
pub async fn connect(pool: &Arc<Pool>, limit: Duration) -> Option<(TcpStream, Lease)> {
    todo!("find a backend in {pool:?} within {limit:?} each")
}

/// Serves one client: copies bytes in both directions until both sides are
/// done. If there is no backend, the client's connection is closed.
pub async fn handle(client: TcpStream, pool: Arc<Pool>, limit: Duration) {
    todo!("pass {client:?} on to one of {pool:?}, connect within {limit:?}")
}

/// Accepts connections until `stop` is cancelled. Then it takes no new ones,
/// waits until the running ones have ended, and returns.
pub async fn serve(
    listener: TcpListener,
    pool: Arc<Pool>,
    limit: Duration,
    stop: CancellationToken,
) {
    todo!("serve {listener:?} with {pool:?} and {limit:?} until {stop:?}")
}

/// One round of health checks: tries to connect to every backend at the same
/// time, the ones that are down included, and reports the results. The real
/// program calls this every few seconds.
pub async fn check_all(pool: &Arc<Pool>, limit: Duration) {
    todo!("check {:?} within {limit:?}", pool.addrs())
}
