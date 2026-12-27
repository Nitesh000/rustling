use bytes::{Bytes, BytesMut};
use redis::{AsyncCommands, aio::MultiplexedConnection};
use redis_protocol::{MAX_LEN, Reply, parse_command, server};

const SET: &str = "*3\r\n$3\r\nSET\r\n$4\r\ncity\r\n$5\r\nKöln\r\n";

fn texts(parts: &[&str]) -> Option<Vec<Bytes>> {
    Some(parts.iter().map(|p| Bytes::copy_from_slice(p.as_bytes())).collect())
}

fn written(reply: Reply) -> String {
    let mut out = BytesMut::new();
    reply.write_to(&mut out);
    String::from_utf8(out.to_vec()).unwrap()
}

#[test]
fn parses_a_command_and_removes_it() {
    let mut buf = BytesMut::from(SET);
    assert_eq!(parse_command(&mut buf), Ok(texts(&["SET", "city", "Köln"])));
    assert!(buf.is_empty(), "left over: {buf:?}");
    assert_eq!(parse_command(&mut buf), Ok(None), "an empty buffer has no command yet");
}

#[test]
fn waits_for_the_rest() {
    for cut in 0..SET.len() {
        let start = &SET.as_bytes()[..cut];
        let mut buf = BytesMut::from(start);
        assert_eq!(parse_command(&mut buf), Ok(None), "only {cut} bytes have arrived: {buf:?}");
        assert_eq!(buf, start, "an incomplete command must stay in the buffer");
    }
}

#[test]
fn takes_one_command_at_a_time() {
    let mut buf = BytesMut::from(format!("{SET}*1\r\n$4\r\nPING\r\n*1\r\n$4").as_str());
    assert_eq!(parse_command(&mut buf), Ok(texts(&["SET", "city", "Köln"])));
    assert_eq!(parse_command(&mut buf), Ok(texts(&["PING"])));
    assert_eq!(parse_command(&mut buf), Ok(None));
    assert_eq!(buf, "*1\r\n$4");
}

#[test]
fn texts_can_hold_anything() {
    let mut buf = BytesMut::from("*2\r\n$6\r\na\r\n$1\n\r\n$0\r\n\r\n");
    assert_eq!(parse_command(&mut buf), Ok(texts(&["a\r\n$1\n", ""])), "the length counts, not the line end");
}

#[test]
fn nonsense_is_an_error() {
    let huge = format!("*1\r\n${}\r\n", MAX_LEN + 1);
    for bad in ["GET / HTTP/1.1\r\n", "*x\r\n", "*1\r\n:5\r\n", "*1\r\n$-5\r\n", "*1\r\n$2\r\nabc\r\n", "*99999999999\r\n", &huge] {
        let r = parse_command(&mut BytesMut::from(bad));
        assert!(r.is_err(), "{bad:?} gave {r:?}. Waiting for more input would never end");
    }
}

#[test]
fn writes_replies() {
    assert_eq!(written(Reply::Simple("OK")), "+OK\r\n");
    assert_eq!(written(Reply::Number(-3)), ":-3\r\n");
    assert_eq!(written(Reply::Text("Köln".into())), "$5\r\nKöln\r\n", "the length is in bytes");
    assert_eq!(written(Reply::Text("".into())), "$0\r\n\r\n", "an empty text is not the same as nothing");
    assert_eq!(written(Reply::Nothing), "$-1\r\n");
    assert_eq!(written(Reply::Error("ERR no".into())), "-ERR no\r\n");
}

async fn connect() -> MultiplexedConnection {
    let addr = server::start().await.unwrap();
    let client = redis::Client::open(format!("redis://{addr}")).unwrap();
    client.get_multiplexed_async_connection().await.unwrap()
}

#[tokio::test]
async fn the_real_client_understands_the_server() {
    let mut redis = connect().await;
    let () = redis.set("city", "Köln").await.unwrap();
    assert_eq!(redis.get::<_, String>("city").await.unwrap(), "Köln");
    assert_eq!(redis.get::<_, Option<String>>("nothing").await.unwrap(), None);
    assert_eq!(redis.incr::<_, _, i64>("visits", 1).await.unwrap_err().code(), Some("ERR"), "INCRBY is unknown here");
    assert_eq!(redis.del::<_, i64>(&["city", "nothing"]).await.unwrap(), 1);
}

#[tokio::test]
async fn pipelines_and_large_values() {
    let mut redis = connect().await;
    let large = vec![b'\r'; 300_000]; // arrives in many pieces
    let mut pipe = redis::pipe();
    pipe.set("large", &large).ignore();
    for _ in 0..100 {
        pipe.cmd("INCR").arg("visits");
    }
    let counts: Vec<i64> = pipe.query_async(&mut redis).await.unwrap();
    assert_eq!(counts, (1..=100).collect::<Vec<i64>>());
    assert!(redis.get::<_, Vec<u8>>("large").await.unwrap() == large, "the large value came back changed");
}
