//! The Redis protocol.

use bytes::{Bytes, BytesMut};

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
        todo!("write {self:?} behind {} bytes", out.len())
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
    todo!("parse {buf:?}, limits {MAX_ARGS} and {MAX_ARG_LEN}")
}
