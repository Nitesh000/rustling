// http_from_scratch: HTTP is only text (one possible solution)

use std::io;

use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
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

/// Reads a line without its line end. `left` is what remains of `MAX_HEAD`.
/// `Ok(None)`: the input ended before the first byte.
async fn read_line<R: AsyncBufRead + Unpin>(input: &mut R, left: &mut usize) -> Result<Option<String>, HttpError> {
    let mut line = Vec::new();
    // `take` stops reading at the limit. Checking the length after `read_line`
    // would be too late: a line without an end would fill the memory first.
    let n = (&mut *input).take(*left as u64).read_until(b'\n', &mut line).await?;
    if n == 0 && *left > 0 {
        return Ok(None);
    }
    *left -= n;
    let Some(text) = line.strip_suffix(b"\r\n") else {
        return Err(HttpError::Bad(if *left == 0 { 431 } else { 400 }));
    };
    match std::str::from_utf8(text) {
        Ok(text) => Ok(Some(text.to_string())),
        Err(_) => Err(HttpError::Bad(400)),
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
    const BAD: HttpError = HttpError::Bad(400);
    let mut left = MAX_HEAD;

    let Some(line) = read_line(input, &mut left).await? else { return Ok(None) };
    let parts: Vec<&str> = line.split(' ').collect();
    let &[method, path, "HTTP/1.1"] = parts.as_slice() else { return Err(BAD) };
    if method.is_empty() || path.is_empty() {
        return Err(BAD);
    }

    let mut headers = Vec::new();
    loop {
        let line = read_line(input, &mut left).await?.ok_or(BAD)?;
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':').ok_or(BAD)?;
        if name.is_empty() || name.contains([' ', '\t']) {
            return Err(BAD);
        }
        headers.push((name.to_ascii_lowercase(), value.trim().to_string()));
    }

    let mut request = Request { method: method.into(), path: path.into(), headers, body: vec![] };
    // Ignoring it would leave the body in the stream, as a "next request".
    if request.header("transfer-encoding").is_some() {
        return Err(HttpError::Bad(501));
    }
    let lengths: Vec<&str> =
        request.headers.iter().filter(|(n, _)| n == "content-length").map(|(_, v)| v.as_str()).collect();
    let len = match lengths[..] {
        [] => 0,
        // `parse` accepts "+5", which other programs may read differently.
        [text] if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) => {
            // A number too large for usize is certainly too large for us.
            text.parse().unwrap_or(usize::MAX)
        }
        _ => return Err(BAD),
    };
    if len > MAX_BODY {
        return Err(HttpError::Bad(413));
    }
    let mut body = vec![0; len];
    match input.read_exact(&mut body).await {
        Ok(_) => request.body = body,
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Err(BAD),
        Err(e) => return Err(e.into()),
    }
    Ok(Some(request))
}

pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Response {
    /// Sends the status line, the header `content-length`, and the body.
    pub async fn write_to<W: AsyncWrite + Unpin>(&self, output: &mut W) -> io::Result<()> {
        let head =
            format!("HTTP/1.1 {} {}\r\ncontent-length: {}\r\n\r\n", self.status, reason(self.status), self.body.len());
        // One write for everything: small packets one by one are slow.
        output.write_all(&[head.as_bytes(), &self.body].concat()).await?;
        output.flush().await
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
