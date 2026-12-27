// redis_protocol: What a Redis client really sends (one possible solution)

pub mod server;

use bytes::{Buf, BufMut, Bytes, BytesMut};

/// The largest text and the longest list that we accept.
pub const MAX_LEN: usize = 1024 * 1024;

#[derive(Debug, PartialEq)]
pub struct ProtocolError(pub &'static str);

/// Reads a line like `*3\r\n` at `*pos` and moves `pos` behind it.
fn read_len(buf: &[u8], pos: &mut usize, mark: u8) -> Result<Option<usize>, ProtocolError> {
    let rest = &buf[*pos..];
    match rest.first() {
        None => return Ok(None),
        Some(&b) if b != mark => return Err(ProtocolError("unexpected type of value")),
        Some(_) => {}
    }
    let Some(end) = rest.iter().position(|&b| b == b'\r') else {
        // No honest length has this many digits, so don't wait for more.
        return if rest.len() > 20 { Err(ProtocolError("length is too long")) } else { Ok(None) };
    };
    let digits = &rest[1..end];
    // `parse` alone would also accept "+3".
    if !digits.iter().all(u8::is_ascii_digit) {
        return Err(ProtocolError("invalid length"));
    }
    let len = std::str::from_utf8(digits)
        .ok()
        .and_then(|s| s.parse().ok())
        .filter(|&n| n <= MAX_LEN)
        .ok_or(ProtocolError("invalid length"))?;
    match rest.get(end + 1) {
        None => Ok(None),
        Some(b'\n') => {
            *pos += end + 2;
            Ok(Some(len))
        }
        Some(_) => Err(ProtocolError("expected a line end")),
    }
}

/// Takes one command from the front of `buf`.
///
/// - `Ok(Some(parts))`: a whole command. Its bytes are removed from `buf`.
/// - `Ok(None)`: the command isn't complete yet. `buf` is unchanged.
/// - `Err(_)`: this is no RESP command, or something is longer than `MAX_LEN`.
pub fn parse_command(buf: &mut BytesMut) -> Result<Option<Vec<Bytes>>, ProtocolError> {
    // First only look, and remember where the texts are. Nothing is removed
    // from `buf` until the whole command is there.
    let mut pos = 0;
    let Some(count) = read_len(buf, &mut pos, b'*')? else { return Ok(None) };
    // No `with_capacity(count)`: the client chose that number.
    let mut ranges = Vec::new();
    for _ in 0..count {
        let Some(len) = read_len(buf, &mut pos, b'$')? else { return Ok(None) };
        let Some(line_end) = buf.get(pos + len..pos + len + 2) else { return Ok(None) };
        if line_end != b"\r\n" {
            return Err(ProtocolError("text is longer than announced"));
        }
        ranges.push(pos..pos + len);
        pos += len + 2;
    }
    let whole = buf.copy_to_bytes(pos);
    // Slices of `Bytes` share the memory, so no text is copied.
    Ok(Some(ranges.into_iter().map(|r| whole.slice(r)).collect()))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    Simple(&'static str),
    Error(String),
    Number(i64),
    Text(Bytes),
    Nothing,
}

impl Reply {
    /// Appends the reply to `out`.
    pub fn write_to(&self, out: &mut BytesMut) {
        match self {
            Reply::Simple(s) => out.put_slice(format!("+{s}\r\n").as_bytes()),
            // A line end inside the message would look like the next reply.
            Reply::Error(s) => out.put_slice(format!("-{}\r\n", s.replace(['\r', '\n'], " ")).as_bytes()),
            Reply::Number(n) => out.put_slice(format!(":{n}\r\n").as_bytes()),
            Reply::Text(t) => {
                out.put_slice(format!("${}\r\n", t.len()).as_bytes());
                out.put_slice(t);
                out.put_slice(b"\r\n");
            }
            Reply::Nothing => out.put_slice(b"$-1\r\n"),
        }
    }
}
