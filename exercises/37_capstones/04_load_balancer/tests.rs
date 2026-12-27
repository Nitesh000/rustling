use load_balancer::pool::Pool;
use load_balancer::{check_all, connect, serve};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpSocket, TcpStream};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

const LIMIT: Duration = Duration::from_secs(5);

fn addr(n: u16) -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], n))
}

fn pool(weights: &[usize]) -> Arc<Pool> {
    Pool::new(
        &weights
            .iter()
            .enumerate()
            .map(|(i, &w)| (addr(i as u16 + 1), w))
            .collect::<Vec<_>>(),
    )
}

/// Picks n times and returns the ports. The leases stay alive in `keep`.
fn picks(pool: &Arc<Pool>, n: usize, keep: &mut Vec<load_balancer::pool::Lease>) -> Vec<u16> {
    let mut ports = vec![];
    for _ in 0..n {
        let lease = pool.pick(&[]).expect("somebody is healthy");
        ports.push(lease.addr().port());
        keep.push(lease);
    }
    ports
}

#[test]
fn pool_equal_backends_take_turns() {
    let p = pool(&[1, 1, 1]);
    assert_eq!(picks(&p, 6, &mut vec![]), [1, 2, 3, 1, 2, 3]);
    for want in [1, 2, 3, 1] {
        let lease = p.pick(&[]).unwrap();
        assert_eq!(
            lease.addr().port(),
            want,
            "also when all of them are idle: else the first one gets everything"
        );
    }
}

#[test]
fn pool_the_least_busy_one_is_next() {
    let p = pool(&[1, 1, 1]);
    let mut leases = vec![];
    picks(&p, 6, &mut leases);
    assert_eq!(p.active(), [2, 2, 2]);
    leases.remove(4);
    assert_eq!(
        p.active(),
        [2, 1, 2],
        "a dropped lease gives its place back"
    );
    assert_eq!(p.pick(&[]).unwrap().addr().port(), 2);
    leases.clear();
    assert_eq!(p.active(), [0, 0, 0]);
}

#[test]
fn pool_weights_share_the_load() {
    let p = pool(&[3, 1]);
    let _ = picks(&p, 8, &mut vec![]);
    let mut leases = vec![];
    picks(&p, 8, &mut leases);
    assert_eq!(p.active(), [6, 2]);
}

#[test]
fn pool_skips_and_empties() {
    let p = pool(&[1, 1]);
    assert_eq!(p.pick(&[addr(1)]).unwrap().addr(), addr(2));
    assert!(p.pick(&[addr(1), addr(2)]).is_none());
    assert!(pool(&[]).pick(&[]).is_none());
}

#[test]
fn pool_failures_in_a_row_take_a_backend_out() {
    let p = pool(&[1, 1]);
    for ok in [false, false, true, false, false] {
        p.report(addr(1), ok);
    }
    assert!(
        p.is_healthy(addr(1)),
        "there were never three failures in a row"
    );
    p.report(addr(1), false);
    assert!(!p.is_healthy(addr(1)));
    assert_eq!(picks(&p, 3, &mut vec![]), [2, 2, 2]);
    p.report(addr(1), true);
    p.report(addr(1), false);
    p.report(addr(1), true);
    assert!(!p.is_healthy(addr(1)), "it needs two successes in a row");
    p.report(addr(1), true);
    assert!(p.is_healthy(addr(1)));
    p.report(addr(1), false);
    p.report(addr(1), false);
    assert!(
        p.is_healthy(addr(1)),
        "after the return the count starts again"
    );
}

/// A backend that answers "name:" and then echoes until the client is done.
async fn backend(name: &'static str, listener: TcpListener) {
    loop {
        let (mut socket, _) = listener.accept().await.unwrap();
        tokio::spawn(async move {
            let _ = socket.write_all(format!("{name}:").as_bytes()).await;
            let (mut r, mut w) = socket.split();
            let _ = tokio::io::copy(&mut r, &mut w).await;
            let _ = w.shutdown().await;
        });
    }
}

async fn start_backend(name: &'static str) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(backend(name, listener));
    addr
}

/// An address where nobody listens. The socket keeps the port reserved, so that
/// no other program can get it. Connections are refused until `listen` is called.
fn dead_addr() -> (SocketAddr, TcpSocket) {
    let socket = TcpSocket::new_v4().unwrap();
    socket.bind(addr(0)).unwrap();
    (socket.local_addr().unwrap(), socket)
}

async fn start_proxy(pool: &Arc<Pool>) -> (SocketAddr, CancellationToken, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let stop = CancellationToken::new();
    let task = tokio::spawn(serve(listener, pool.clone(), LIMIT, stop.clone()));
    (addr, stop, task)
}

/// Sends a text, closes the writing side, reads everything.
async fn ask(proxy: SocketAddr, text: &str) -> String {
    let mut socket = TcpStream::connect(proxy).await.unwrap();
    socket.write_all(text.as_bytes()).await.unwrap();
    socket.shutdown().await.unwrap();
    let mut answer = String::new();
    socket.read_to_string(&mut answer).await.unwrap();
    answer
}

#[tokio::test]
async fn proxy_copies_in_both_directions() {
    let pool = Pool::new(&[(start_backend("a").await, 1), (start_backend("b").await, 1)]);
    let (proxy, _, _) = start_proxy(&pool).await;
    assert_eq!(ask(proxy, "hello").await, "a:hello");
    assert_eq!(ask(proxy, "").await, "b:");
    let big = "x".repeat(1_000_000);
    let mut socket = TcpStream::connect(proxy).await.unwrap();
    let (mut r, mut w) = socket.split();
    let mut answer = String::new();
    let send = async {
        w.write_all(big.as_bytes()).await.unwrap();
        w.shutdown().await.unwrap();
    };
    let (_, n) = tokio::join!(send, r.read_to_string(&mut answer));
    assert_eq!(n.unwrap(), 1_000_002, "every byte must arrive");
}

#[tokio::test]
async fn proxy_serves_clients_at_the_same_time() {
    let pool = Pool::new(&[(start_backend("a").await, 1), (start_backend("b").await, 1)]);
    let (proxy, _, _) = start_proxy(&pool).await;
    let mut open = vec![];
    for _ in 0..4 {
        let mut socket = TcpStream::connect(proxy).await.unwrap();
        let mut name = [0; 2];
        // Reading the name proves that a backend is connected.
        socket.read_exact(&mut name).await.unwrap();
        open.push(socket);
    }
    assert_eq!(
        pool.active(),
        [2, 2],
        "four open connections on two backends"
    );
    for mut socket in open {
        socket.shutdown().await.unwrap();
        let mut rest = vec![];
        socket.read_to_end(&mut rest).await.unwrap();
    }
    while pool.active() != [0, 0] {
        tokio::task::yield_now().await; // ends when the proxy has cleaned up
    }
}

#[tokio::test]
async fn proxy_fails_over_without_the_client_noticing() {
    let (dead, _socket) = dead_addr();
    let alive = start_backend("ok").await;
    let pool = Pool::new(&[(dead, 1), (alive, 1)]);
    let (proxy, _, _) = start_proxy(&pool).await;
    for i in 0..10 {
        assert_eq!(ask(proxy, "x").await, "ok:x", "request {i}");
    }
    assert!(
        !pool.is_healthy(dead),
        "after three failures it gets no more traffic"
    );
    assert!(pool.is_healthy(alive));
}

#[tokio::test]
async fn proxy_closes_the_connection_without_backends() {
    let (dead, _socket) = dead_addr();
    let pool = Pool::new(&[(dead, 1)]);
    assert!(
        connect(&pool, LIMIT).await.is_none(),
        "one attempt per backend and client, not an endless loop"
    );
    assert_eq!(pool.active(), [0], "the failed attempt gave its place back");
    let (proxy, _, _) = start_proxy(&pool).await;
    let mut socket = TcpStream::connect(proxy).await.unwrap();
    let mut answer = vec![];
    let _ = socket.read_to_end(&mut answer).await; // the end or an error, but no waiting
    assert!(answer.is_empty());
}

#[tokio::test]
async fn health_checks_bring_a_backend_back() {
    let (addr, socket) = dead_addr();
    let alive = start_backend("ok").await;
    let pool = Pool::new(&[(addr, 1), (alive, 1)]);
    for _ in 0..3 {
        check_all(&pool, LIMIT).await;
    }
    assert!(!pool.is_healthy(addr), "three rounds without an answer");
    assert!(pool.is_healthy(alive));

    tokio::spawn(backend("back", socket.listen(16).unwrap()));
    check_all(&pool, LIMIT).await;
    check_all(&pool, LIMIT).await;
    assert!(
        pool.is_healthy(addr),
        "nobody sends clients to a dead backend, so only the checks can bring it back"
    );
}

#[tokio::test]
async fn serve_stops_gracefully() {
    let pool = Pool::new(&[(start_backend("a").await, 1)]);
    let (proxy, stop, task) = start_proxy(&pool).await;
    let mut socket = TcpStream::connect(proxy).await.unwrap();
    let mut name = [0; 2];
    socket.read_exact(&mut name).await.unwrap();
    stop.cancel();
    while let Ok(mut late) = TcpStream::connect(proxy).await {
        let _ = late.read(&mut [0; 2]).await; // the signal needs a moment to arrive
    }
    assert!(!task.is_finished(), "a client is still connected");
    socket.write_all(b"bye").await.unwrap();
    socket.shutdown().await.unwrap();
    let mut rest = String::new();
    socket.read_to_string(&mut rest).await.unwrap();
    assert_eq!(rest, "bye", "running connections may finish");
    task.await.unwrap();
}
