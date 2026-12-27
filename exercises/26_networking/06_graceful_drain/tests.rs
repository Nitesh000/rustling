use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use graceful_drain::{Drained, serve};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, mpsc};
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

const LONG: Duration = Duration::from_secs(10);

struct Server {
    addr: SocketAddr,
    stop: CancellationToken,
    /// Each permit lets one "slow" request finish.
    slow: Arc<Semaphore>,
    /// Gets a message when a handler starts.
    started: mpsc::UnboundedReceiver<()>,
    task: JoinHandle<Drained>,
}

async fn start(grace: Duration) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (stop, slow) = (CancellationToken::new(), Arc::new(Semaphore::new(0)));
    let (tx, started) = mpsc::unbounded_channel();
    let permits = slow.clone();
    let handler = move |line: String| {
        let (permits, tx) = (permits.clone(), tx.clone());
        async move {
            let _ = tx.send(());
            if line == "slow" {
                permits.acquire().await.unwrap().forget();
            }
            line.to_uppercase()
        }
    };
    let task = tokio::spawn(serve(listener, handler, stop.clone(), grace));
    Server { addr, stop, slow, started, task }
}

struct Client(BufReader<TcpStream>);

impl Client {
    async fn new(s: &Server) -> Client {
        Client(BufReader::new(TcpStream::connect(s.addr).await.unwrap()))
    }
    async fn send(&mut self, line: &str) {
        self.0.write_all(format!("{line}\n").as_bytes()).await.unwrap();
    }
    /// The next line, or "" when the server has closed the connection.
    async fn receive(&mut self) -> String {
        let mut line = String::new();
        match timeout(LONG, self.0.read_line(&mut line)).await {
            Err(_) => panic!("the server neither answers nor closes the connection"),
            Ok(Err(_)) => String::new(),
            Ok(Ok(_)) => line.trim_end().to_string(),
        }
    }
}

async fn end(task: JoinHandle<Drained>) -> Drained {
    timeout(LONG, task).await.expect("the server doesn't stop").unwrap()
}

#[tokio::test]
async fn serves_as_usual() {
    let s = start(LONG).await;
    let (mut a, mut b) = (Client::new(&s).await, Client::new(&s).await);
    for text in ["one", "two"] {
        a.send(text).await;
        b.send(text).await;
        assert_eq!((a.receive().await, b.receive().await), (text.to_uppercase(), text.to_uppercase()));
    }
}

#[tokio::test]
async fn a_running_request_gets_its_answer() {
    let mut s = start(Duration::from_secs(60)).await;
    let mut c = Client::new(&s).await;
    c.send("slow").await;
    s.started.recv().await.unwrap();
    s.stop.cancel();
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
    assert!(!s.task.is_finished(), "the server returned while a request was still running");
    s.slow.add_permits(1);
    assert_eq!(c.receive().await, "SLOW", "the request was already running, so it must get its answer");
    assert_eq!(c.receive().await, "", "after the answer, the connection closes");
    assert_eq!(end(s.task).await, Drained { finished: 1, aborted: 0 });
}

#[tokio::test]
async fn idle_connections_do_not_delay_the_stop() {
    // The time to finish is so long that waiting for it fails the test.
    let s = start(Duration::from_secs(3600)).await;
    let mut c = Client::new(&s).await;
    c.send("hi").await;
    assert_eq!(c.receive().await, "HI");
    s.stop.cancel();
    assert_eq!(end(s.task).await, Drained { finished: 1, aborted: 0 }, "the client only waits, so close at once");
    assert_eq!(c.receive().await, "");
}

#[tokio::test]
async fn no_new_connections_while_draining() {
    let mut s = start(Duration::from_secs(60)).await;
    let mut c = Client::new(&s).await;
    c.send("slow").await;
    s.started.recv().await.unwrap();
    s.stop.cancel();
    // The port has to close soon, although a request is still running.
    let closed = timeout(LONG, async {
        while TcpStream::connect(s.addr).await.is_ok() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    });
    assert!(closed.await.is_ok(), "drop the listener first. New clients should go to another server at once");
    s.slow.add_permits(1);
    assert_eq!(c.receive().await, "SLOW");
}

#[tokio::test]
async fn requests_that_never_end_are_cut_off() {
    let mut s = start(Duration::from_millis(100)).await;
    let (mut stuck1, mut stuck2, idle) = (Client::new(&s).await, Client::new(&s).await, Client::new(&s).await);
    stuck1.send("slow").await;
    stuck2.send("slow").await;
    s.started.recv().await.unwrap();
    s.started.recv().await.unwrap();
    let mut idle = idle;
    idle.send("x").await;
    assert_eq!(idle.receive().await, "X");
    s.stop.cancel();
    assert_eq!(end(s.task).await, Drained { finished: 1, aborted: 2 });
    assert_eq!(stuck1.receive().await, "", "the connection is closed");
    s.slow.add_permits(2);
    tokio::task::yield_now().await;
    assert_eq!(s.slow.available_permits(), 2, "a cut off request must not go on in the background");
}
