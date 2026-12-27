use bytes::{Bytes, BytesMut};
use redis_server::db::{Db, NOT_A_NUMBER, SYNTAX, WRONG_TYPE};
use redis_server::resp::{Reply, parse};
use redis_server::{Clock, serve};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

fn encode(reply: Reply) -> String {
    let mut out = vec![];
    reply.write(&mut out);
    String::from_utf8(out).unwrap()
}

#[test]
fn resp_writes_replies() {
    assert_eq!(encode(Reply::Simple("OK")), "+OK\r\n");
    assert_eq!(encode(Reply::Int(-7)), ":-7\r\n");
    assert_eq!(encode(Reply::Nil), "$-1\r\n");
    assert_eq!(encode(Reply::Bulk("a\r\nb".into())), "$4\r\na\r\nb\r\n");
    assert_eq!(
        encode(Reply::Array(vec![Reply::Int(1), Reply::Bulk("".into())])),
        "*2\r\n:1\r\n$0\r\n\r\n"
    );
    assert_eq!(
        encode(Reply::Error("ERR a\r\n+OK".into()))
            .matches("\r\n")
            .count(),
        1,
        "an error is one line, or a client could be fooled with a second reply"
    );
}

const GET: &[u8] = b"*2\r\n$3\r\nGET\r\n$6\r\nna\r\nme\r\n";

#[test]
fn resp_parses_commands_in_pieces() {
    for cut in 0..GET.len() {
        let mut buf = BytesMut::from(&GET[..cut]);
        assert_eq!(parse(&mut buf), Ok(None), "only {cut} bytes have arrived");
        assert_eq!(
            &buf[..],
            &GET[..cut],
            "an incomplete command stays in the buffer"
        );
        buf.extend_from_slice(&GET[cut..]);
        assert_eq!(
            parse(&mut buf),
            Ok(Some(vec!["GET".into(), "na\r\nme".into()]))
        );
        assert!(buf.is_empty());
    }
}

#[test]
fn resp_parses_one_command_after_the_other() {
    let mut buf = BytesMut::from(&[GET, b"*0\r\n", b"*1\r\n$4\r\nPING\r\n", b"*1"].concat()[..]);
    assert_eq!(parse(&mut buf).unwrap().unwrap().len(), 2);
    assert_eq!(
        parse(&mut buf),
        Ok(Some(vec!["PING".into()])),
        "empty commands are skipped"
    );
    assert_eq!(parse(&mut buf), Ok(None));
    assert_eq!(&buf[..], b"*1", "the start of the next command");
}

#[test]
fn resp_refuses_nonsense() {
    let endless = format!("*{}", "1".repeat(100));
    for bad in [
        "GET / HTTP/1.1\r\n",
        "*x\r\n",
        "*-3\r\n",
        "*1\r\n:5\r\n",
        "*1\r\n$-1\r\n",
        "*1\r\n$3\r\nabcd\r\n",
        "*99999999999\r\n",
        "*1\r\n$99999999999999\r\n",
        &endless,
    ] {
        assert!(
            parse(&mut BytesMut::from(bad)).is_err(),
            "{bad:?} can never become a command"
        );
    }
}

/// A database with a clock in milliseconds.
#[derive(Default)]
struct Shell(Db, u64);

impl Shell {
    fn run(&mut self, line: &str) -> Reply {
        let args: Vec<Bytes> = line
            .split(' ')
            .map(|a| Bytes::copy_from_slice(a.as_bytes()))
            .collect();
        self.0.execute(Duration::from_millis(self.1), &args)
    }

    #[track_caller]
    fn check(&mut self, line: &str, want: Reply) {
        assert_eq!(self.run(line), want, "{line} at {} ms", self.1);
    }
}

fn bulk(text: &str) -> Reply {
    Reply::Bulk(Bytes::copy_from_slice(text.as_bytes()))
}

fn err(text: &str) -> Reply {
    Reply::Error(text.into())
}

const OK: Reply = Reply::Simple("OK");

#[test]
fn db_basic_commands() {
    let mut s = Shell::default();
    s.check("PING", Reply::Simple("PONG"));
    s.check("ping hi", bulk("hi"));
    s.check("ECHO x", bulk("x"));
    s.check("GET a", Reply::Nil);
    s.check("SET a 1", OK);
    s.check("set b 2", OK);
    s.check("GET a", bulk("1"));
    s.check("EXISTS a b c a", Reply::Int(3));
    s.check("DEL a b c a", Reply::Int(2));
    s.check("GET a", Reply::Nil);
}

#[test]
fn db_errors() {
    let mut s = Shell::default();
    s.check("FLY me", err("ERR unknown command 'FLY'"));
    s.check(
        "GET",
        err("ERR wrong number of arguments for 'get' command"),
    );
    s.check(
        "DEL",
        err("ERR wrong number of arguments for 'del' command"),
    );
    s.check(
        "Rpush a",
        err("ERR wrong number of arguments for 'rpush' command"),
    );
    for options in ["EX", "NX XX", "EX 1 PX 1", "FOO"] {
        s.check(&format!("SET a 1 {options}"), err(SYNTAX));
    }
    s.check("SET a 1 EX ten", err(NOT_A_NUMBER));
    s.check("SET a 1 EX 0", err("ERR invalid expire time"));
    s.check("SET a 1 PX -5", err("ERR invalid expire time"));
    s.check("GET a", Reply::Nil);
}

#[test]
fn db_set_with_conditions() {
    let mut s = Shell::default();
    s.check("SET a 1 XX", Reply::Nil);
    s.check("SET a 1 NX", OK);
    s.check("SET a 2 nx", Reply::Nil);
    s.check("GET a", bulk("1"));
    s.check("SET a 3 XX ex 10", OK);
    s.1 = 10_000;
    s.check("SET a 4 NX", OK);
}

#[test]
fn db_expiry() {
    let mut s = Shell::default();
    s.check("SET a 1 PX 1500", OK);
    s.check("TTL a", Reply::Int(2));
    s.check("PTTL a", Reply::Int(1500));
    s.1 = 1499;
    s.check("GET a", bulk("1"));
    s.check("INCR a", Reply::Int(2));
    s.check("PTTL a", Reply::Int(1));
    s.1 = 1500;
    for (line, want) in [
        ("GET a", Reply::Nil),
        ("EXISTS a", Reply::Int(0)),
        ("DEL a", Reply::Int(0)),
        ("TTL a", Reply::Int(-2)),
        ("EXPIRE a 5", Reply::Int(0)),
    ] {
        let mut s = Shell(Db::default(), 0);
        s.run("SET a 1 PX 1500");
        s.1 = 1500;
        s.check(line, want);
    }
    s.check("INCR a", Reply::Int(1));
    s.check("TTL a", Reply::Int(-1));
    s.check("EXPIRE a 10", Reply::Int(1));
    s.check("SET a 5", OK);
    s.check("TTL a", Reply::Int(-1));
    s.check("EXPIRE a -1", Reply::Int(1));
    s.check("EXISTS a", Reply::Int(0));
}

#[test]
fn db_numbers() {
    let mut s = Shell::default();
    s.check("INCRBY n -5", Reply::Int(-5));
    s.check("INCR n", Reply::Int(-4));
    s.check("GET n", bulk("-4"));
    s.check("SET n 9223372036854775807", OK);
    s.check("INCR n", err(NOT_A_NUMBER));
    s.check("GET n", bulk("9223372036854775807"));
    s.check("SET n abc", OK);
    s.check("INCR n", err(NOT_A_NUMBER));
}

#[test]
fn db_lists() {
    let mut s = Shell::default();
    let list = |items: &[&str]| Reply::Array(items.iter().map(|i| bulk(i)).collect());
    s.check("LRANGE l 0 -1", list(&[]));
    s.check("RPUSH l a b", Reply::Int(2));
    s.check("RPUSH l c", Reply::Int(3));
    for (range, want) in [
        ("0 -1", &["a", "b", "c"][..]),
        ("1 1", &["b"]),
        ("-2 -1", &["b", "c"]),
        ("-9 9", &["a", "b", "c"]),
        ("2 1", &[]),
        ("5 9", &[]),
        ("0 -9", &[]),
    ] {
        s.check(&format!("LRANGE l {range}"), list(want));
    }
    s.check("GET l", err(WRONG_TYPE));
    s.check("INCR l", err(WRONG_TYPE));
    s.check("SET l text", OK);
    s.check("RPUSH l a", err(WRONG_TYPE));
    s.check("LRANGE l 0 1", err(WRONG_TYPE));
}

async fn start() -> (SocketAddr, Arc<AtomicU64>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let millis = Arc::new(AtomicU64::new(0));
    let m = millis.clone();
    let clock: Clock = Arc::new(move || Duration::from_millis(m.load(Ordering::SeqCst)));
    tokio::spawn(serve(listener, Arc::new(Mutex::new(Db::default())), clock));
    (addr, millis)
}

#[tokio::test]
async fn server_works_with_a_real_client() {
    let (addr, millis) = start().await;
    let client = redis::Client::open(format!("redis://{addr}/?protocol=resp2")).unwrap();
    let mut anna = client.get_multiplexed_async_connection().await.unwrap();
    let mut ben = client.get_multiplexed_async_connection().await.unwrap();
    let set: String = redis::cmd("SET")
        .arg("name")
        .arg("Ünï\r\n")
        .arg("EX")
        .arg(5)
        .query_async(&mut anna)
        .await
        .unwrap();
    assert_eq!(set, "OK");
    let get = redis::cmd("GET").arg("name").to_owned();
    let name: Option<String> = get.query_async(&mut ben).await.unwrap();
    assert_eq!(
        name.as_deref(),
        Some("Ünï\r\n"),
        "all clients see the same data"
    );
    millis.store(5000, Ordering::SeqCst);
    let name: Option<String> = get.query_async(&mut ben).await.unwrap();
    assert_eq!(name, None);

    let mut pipe = redis::pipe();
    (0..500).for_each(|_| {
        pipe.cmd("INCR").arg("n");
    });
    let answers: Vec<i64> = pipe.query_async(&mut anna).await.unwrap();
    assert_eq!(
        answers,
        (1..=500).collect::<Vec<_>>(),
        "500 commands in one go, with the replies in order"
    );
}

#[tokio::test]
async fn server_counts_right_with_many_clients() {
    let (addr, _) = start().await;
    let client = redis::Client::open(format!("redis://{addr}/?protocol=resp2")).unwrap();
    let mut tasks = vec![];
    for _ in 0..10 {
        let mut c = client.get_multiplexed_async_connection().await.unwrap();
        tasks.push(tokio::spawn(async move {
            for _ in 0..50 {
                let _: i64 = redis::cmd("INCR")
                    .arg("n")
                    .query_async(&mut c)
                    .await
                    .unwrap();
            }
        }));
    }
    for task in tasks {
        task.await.unwrap();
    }
    let mut c = client.get_multiplexed_async_connection().await.unwrap();
    let n: i64 = redis::cmd("GET")
        .arg("n")
        .query_async(&mut c)
        .await
        .unwrap();
    assert_eq!(n, 500);
}

#[tokio::test]
async fn server_ends_a_connection_that_speaks_something_else() {
    let (addr, _) = start().await;
    let mut socket = TcpStream::connect(addr).await.unwrap();
    socket.write_all(b"*1\r\n$4\r\nPING\r\nGET").await.unwrap();
    let mut answer = String::new();
    socket.read_to_string(&mut answer).await.unwrap();
    assert!(
        answer.starts_with("+PONG\r\n-ERR"),
        "first the good command, then one error, then the end: {answer:?}"
    );

    let mut other = TcpStream::connect(addr).await.unwrap();
    other.write_all(b"*1\r\n$4\r\nPING\r\n").await.unwrap();
    let mut pong = [0; 7];
    other.read_exact(&mut pong).await.unwrap();
    assert_eq!(&pong, b"+PONG\r\n", "other clients are not affected");
}
