// http_from_scratch: HTTP is only text
//
// axum and hyper do this for you. Doing it once yourself takes away the magic.
// A request and its response look like this, and every line ends with \r\n:
//
//     POST /notes HTTP/1.1          HTTP/1.1 200 OK
//     Host: example.com             content-length: 2
//     Content-Length: 5
//                                   ok
//     hello
//
// An empty line ends the headers. Then comes the body, and `Content-Length`
// says how many bytes it has. Afterwards the connection stays open for the
// next request.
//
// Everything a client sends can be wrong or hostile. A server needs a limit
// for everything that it stores. And if two programs disagree about where a
// request ends, attackers can hide a second one inside ("request smuggling").
// So refuse everything that isn't clear.
//
// YOUR TASK: write `read_request` and `Response::write_to`. `serve` calls them.
//
// Check it:  cargo run -- check http_from_scratch
// Stuck?     cargo run -- hint http_from_scratch

use std::io;

use tokio::io::{AsyncBufRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

/// For the request line and all headers together, in bytes.
pub const MAX_HEAD: usize = 8 * 1024;
pub const MAX_BODY: usize = 1024 * 1024;

#[derive(Debug, PartialEq)]
pub struct Request {
    pub method: String,
    pub path: String,
    /// The names are in lower case. Spaces around the values are removed.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    /// The first header with this name. Give the name in lower case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

#[derive(Debug)]
pub enum HttpError {
    /// Not a valid request. Answer with this status: 400, 413, 431 or 501.
    Bad(u16),
    /// The connection broke.
    Io(io::Error),
}

impl From<io::Error> for HttpError {
    fn from(e: io::Error) -> Self {
        HttpError::Io(e)
    }
}

/// Reads one request. `Ok(None)`: the client closed the connection before the
/// first byte of a request, which is fine.
///
/// - 400: the request line isn't "METHOD PATH HTTP/1.1", a header has no
///   colon or a space before it, a line isn't UTF-8, `Content-Length` isn't a
///   plain number or appears twice, or the input ends too early.
/// - 413: the body is longer than `MAX_BODY`. Don't read it.
/// - 431: the request line and the headers are longer than `MAX_HEAD`.
/// - 501: there is a `Transfer-Encoding`, which we don't support.
pub async fn read_request<R: AsyncBufRead + Unpin>(input: &mut R) -> Result<Option<Request>, HttpError> {
    let _ = input;
    todo!("read the request line, the headers and the body")
}

pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Response {
    /// Sends the status line, the header `content-length`, and the body.
    pub async fn write_to<W: AsyncWrite + Unpin>(&self, output: &mut W) -> io::Result<()> {
        let _ = output;
        todo!("send {} {}", self.status, reason(self.status))
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        413 => "Content Too Large",
        431 => "Request Header Fields Too Large",
        501 => "Not Implemented",
        _ => "Unknown",
    }
}

/// Answers all requests of one connection.
pub async fn serve(stream: TcpStream, handler: fn(Request) -> Response) -> io::Result<()> {
    let mut stream = BufReader::new(stream);
    loop {
        match read_request(&mut stream).await {
            Ok(None) => return Ok(()),
            Ok(Some(request)) => {
                let close = request.header("connection").is_some_and(|v| v.eq_ignore_ascii_case("close"));
                handler(request).write_to(&mut stream).await?;
                if close {
                    return stream.shutdown().await;
                }
            }
            Err(HttpError::Bad(status)) => {
                // Nobody knows where the next request starts, so hang up.
                Response { status, body: vec![] }.write_to(&mut stream).await?;
                return stream.shutdown().await;
            }
            Err(HttpError::Io(e)) => return Err(e),
        }
    }
}
