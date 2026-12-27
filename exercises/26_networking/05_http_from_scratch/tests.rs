use http_from_scratch::{HttpError, MAX_BODY, MAX_HEAD, Request, Response, read_request, serve};
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

async fn read(mut text: &[u8]) -> Result<Option<Request>, HttpError> {
    read_request(&mut text).await
}

/// The status for a request that must be refused.
async fn status(text: &str) -> u16 {
    match read(text.as_bytes()).await {
        Err(HttpError::Bad(status)) => status,
        other => panic!("{:?}... should be refused, but gave {other:?}", text.chars().take(80).collect::<String>()),
    }
}

#[tokio::test]
async fn reads_a_request() {
    let r = read(b"POST /notes?a=b HTTP/1.1\r\nHost: x.org:80\r\nCONTENT-length:  5 \r\n\r\nhello").await;
    let r = r.unwrap().unwrap();
    assert_eq!((r.method.as_str(), r.path.as_str(), r.body.as_slice()), ("POST", "/notes?a=b", &b"hello"[..]));
    assert_eq!(r.header("host"), Some("x.org:80"), "only the first colon separates");
    assert_eq!(r.header("content-length"), Some("5"), "names in lower case, values without spaces around");
}

#[tokio::test]
async fn reads_one_request_after_the_other() {
    let mut input = &b"PUT /1 HTTP/1.1\r\nContent-Length: 2\r\n\r\n\r\nGET /2 HTTP/1.1\r\n\r\n"[..];
    let first = read_request(&mut input).await.unwrap().unwrap();
    assert_eq!(first.body, b"\r\n", "the length decides, whatever the bytes are");
    let second = read_request(&mut input).await.unwrap().unwrap();
    assert_eq!((second.path.as_str(), second.body.len()), ("/2", 0), "without a length there is no body");
    assert!(read_request(&mut input).await.unwrap().is_none(), "the end between two requests is normal");
}

#[tokio::test]
async fn refuses_broken_requests() {
    for text in [
        "\r\n\r\n",
        "GET /\r\n\r\n",
        "GET / HTTP/1.1 x\r\n\r\n",
        "GET / HTTP/3\r\n\r\n",
        "GET  HTTP/1.1\r\n\r\n",
        "GET / HTTP/1.1\r\nno colon\r\n\r\n",
        "GET / HTTP/1.1\r\nHost : x\r\n\r\n",
        "GET / HTTP/1.1\r\nHost: x\r\n", // ends inside the headers
        "GET / HT",
        "POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\nhel",
    ] {
        assert_eq!(status(text).await, 400, "{text:?}");
    }
    let not_utf8 = read(b"GET /\xff HTTP/1.1\r\n\r\n").await;
    assert!(matches!(not_utf8, Err(HttpError::Bad(400))), "{not_utf8:?}");
}

#[tokio::test]
async fn refuses_unclear_lengths() {
    for lengths in ["Content-Length: +2", "Content-Length: -2", "Content-Length: 2, 2", "Content-Length:",
        "Content-Length: 2\r\ncontent-length: 40"]
    {
        let text = format!("POST / HTTP/1.1\r\n{lengths}\r\n\r\nhi");
        assert_eq!(status(&text).await, 400, "{lengths:?} can be read in two ways");
    }
    let chunked = "POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\nContent-Length: 2\r\n\r\n0\r\n\r\n";
    assert_eq!(status(chunked).await, 501, "ignoring the header would turn the body into a second request");
}

#[tokio::test]
async fn refuses_bodies_that_are_too_long() {
    for len in [(MAX_BODY + 1).to_string(), "99999999999999999999999999".to_string()] {
        assert_eq!(status(&format!("POST / HTTP/1.1\r\nContent-Length: {len}\r\n\r\n")).await, 413);
    }
}

#[tokio::test]
async fn the_head_has_a_limit() {
    let fits = format!("GET / HTTP/1.1\r\nA: {}\r\n\r\n", "a".repeat(MAX_HEAD - 100));
    assert!(read(fits.as_bytes()).await.is_ok());
    let long = format!("GET / HTTP/1.1\r\nA: {}\r\n\r\n", "a".repeat(MAX_HEAD));
    assert_eq!(status(&long).await, 431, "one long header");
    let many = format!("GET / HTTP/1.1\r\n{}\r\n", "A: b\r\n".repeat(MAX_HEAD / 6));
    assert_eq!(status(&many).await, 431, "many short headers together are too long as well");
}

#[tokio::test]
async fn an_endless_line_ends() {
    // Never sends a line end. Without a limit this fills the whole memory.
    let endless = tokio::io::repeat(b'x').take(200_000_000);
    let mut input = tokio::io::BufReader::new(endless);
    let r = read_request(&mut input).await;
    assert!(matches!(r, Err(HttpError::Bad(431))), "{r:?}");
    let read = 200_000_000 - input.get_ref().limit();
    assert!(read < 100_000, "stop reading at the limit. {read} bytes were read");
}

#[tokio::test]
async fn writes_a_response() {
    let mut out = Vec::new();
    Response { status: 404, body: "nö".into() }.write_to(&mut out).await.unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "HTTP/1.1 404 Not Found\r\ncontent-length: 3\r\n\r\nnö");
}

#[tokio::test]
async fn a_real_client_can_talk_to_it() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/shout", listener.local_addr().unwrap());
    tokio::spawn(async move {
        // Accepts only once: both requests have to use the same connection.
        let (stream, _) = listener.accept().await.unwrap();
        drop(listener);
        serve(stream, |r| Response { status: 200, body: r.body.to_ascii_uppercase() }).await
    });
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    for text in ["hello".to_string(), "x".repeat(500_000)] {
        let answer = client.post(&url).body(text.clone()).send().await.unwrap();
        assert_eq!(answer.status(), 200);
        assert!(answer.text().await.unwrap() == text.to_uppercase());
    }
}
