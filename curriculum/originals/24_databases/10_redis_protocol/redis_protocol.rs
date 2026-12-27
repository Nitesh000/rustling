// redis_protocol: What a Redis client really sends
//
// Redis is a very fast key-value store, mostly used as a cache. Its protocol,
// RESP, is so simple that you can read it. A command is a list of texts.
// `SET city Köln` looks like this (each \r\n is a line end):
//
//     *3\r\n  $3\r\nSET\r\n  $4\r\ncity\r\n  $5\r\nKöln\r\n
//
// `*3` announces 3 texts, and `$5` a text of 5 bytes (ö has two). Replies:
//
//     +OK\r\n    -ERR wrong\r\n    :42\r\n    $4\r\nabcd\r\n    $-1\r\n
//     simple     error             number     text              nothing
//
// TCP delivers bytes, not messages. A command can arrive in pieces, and
// several can arrive at once.
//
// YOUR TASK: write `parse_command` and `Reply::write_to`. server.rs is a small
// Redis server that uses them. The tests talk to it with the real `redis`
// crate.
//
// Check it:  cargo run -- check redis_protocol
// Stuck?     cargo run -- hint redis_protocol

pub mod server;

use bytes::{Bytes, BytesMut};

/// The largest text and the longest list that we accept.
pub const MAX_LEN: usize = 1024 * 1024;

#[derive(Debug, PartialEq)]
pub struct ProtocolError(pub &'static str);

/// Takes one command from the front of `buf`.
///
/// - `Ok(Some(parts))`: a whole command. Its bytes are removed from `buf`.
/// - `Ok(None)`: the command isn't complete yet. `buf` is unchanged.
/// - `Err(_)`: this is no RESP command, or something is longer than `MAX_LEN`.
pub fn parse_command(buf: &mut BytesMut) -> Result<Option<Vec<Bytes>>, ProtocolError> {
    todo!("parse {buf:?}")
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
        let _ = out;
        todo!("write {self:?}")
    }
}
