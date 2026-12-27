//! The Redis protocol.

use bytes::{Bytes, BytesMut};
use std::ops::Range;

/// Limits of the real server. Without them a client could announce a string of
/// a million gigabytes, and we would wait for it and keep every byte.
pub const MAX_ARGS: i64 = 1024 * 1024;
pub const MAX_ARG_LEN: i64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    /// A short fixed text such as OK.
    Simple(&'static str),
    /// A text that begins with a code such as ERR or WRONGTYPE.
    Error(String),
    Int(i64),
    Bulk(Bytes),
    Nil,
    Array(Vec<Reply>),
}

impl Reply {
    /// Appends the reply in RESP to `out`.
    pub fn write(&self, out: &mut Vec<u8>) {
        match self {
            Reply::Simple(text) => out.extend(format!("+{text}\r\n").bytes()),
            Reply::Error(text) => {
                // A line break inside would end the error too early, and the
                // rest would look like the next reply.
                let text = text.replace(['\r', '\n'], " ");
                out.extend(format!("-{text}\r\n").bytes());
            }
            Reply::Int(n) => out.extend(format!(":{n}\r\n").bytes()),
            Reply::Bulk(bytes) => {
                out.extend(format!("${}\r\n", bytes.len()).bytes());
                out.extend_from_slice(bytes);
                out.extend(b"\r\n");
            }
            Reply::Nil => out.extend(b"$-1\r\n"),
            Reply::Array(items) => {
                out.extend(format!("*{}\r\n", items.len()).bytes());
                items.iter().for_each(|item| item.write(out));
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct ProtocolError(pub &'static str);

/// Takes the first command out of the buffer and returns its arguments.
///
/// - `Ok(None)`: it is not complete yet. The buffer stays as it is.
/// - `Err`: this can never become a command: something else than `*` or `$`
///   where a type should be, a length that is no number, or that is negative or
///   above the limit, or no \r\n behind a string.
/// - An empty command (`*0\r\n`) is skipped.
pub fn parse(buf: &mut BytesMut) -> Result<Option<Vec<Bytes>>, ProtocolError> {
    loop {
        let Some((count, mut pos)) = length(buf, 0, b'*', MAX_ARGS)? else {
            return Ok(None);
        };
        // No `with_capacity(count)`: ten bytes from a stranger must not make
        // us reserve megabytes.
        let mut ranges: Vec<Range<usize>> = Vec::new();
        for _ in 0..count {
            let Some((len, start)) = length(buf, pos, b'$', MAX_ARG_LEN)? else {
                return Ok(None);
            };
            let end = start + len;
            let Some(line_end) = buf.get(end..end + 2) else {
                return Ok(None);
            };
            if line_end != b"\r\n" {
                return Err(ProtocolError("expected a line break behind the string"));
            }
            ranges.push(start..end);
            pos = end + 2;
        }
        // Only now it is certain that the command is complete.
        let command = buf.split_to(pos).freeze();
        if !ranges.is_empty() {
            return Ok(Some(ranges.into_iter().map(|r| command.slice(r)).collect()));
        }
    }
}

/// Reads a line like `*3\r\n` at `pos`. Returns the number and the position
/// behind the line, or `None` if the line is not complete.
fn length(
    buf: &[u8],
    pos: usize,
    kind: u8,
    max: i64,
) -> Result<Option<(usize, usize)>, ProtocolError> {
    let rest = &buf[pos..];
    match rest.first() {
        None => return Ok(None),
        Some(&b) if b != kind => return Err(ProtocolError("unexpected type byte")),
        Some(_) => {}
    }
    // No i64 has more than 20 characters. So a longer line is wrong, even if
    // its end has not arrived.
    let window = &rest[1..rest.len().min(24)];
    let Some(end) = window.windows(2).position(|w| w == b"\r\n") else {
        return if window.len() < 23 {
            Ok(None)
        } else {
            Err(ProtocolError("invalid length"))
        };
    };
    std::str::from_utf8(&window[..end])
        .ok()
        .and_then(|text| text.parse::<i64>().ok())
        .filter(|n| (0..=max).contains(n))
        .map(|n| Some((n as usize, pos + 1 + end + 2)))
        .ok_or(ProtocolError("invalid length"))
}
