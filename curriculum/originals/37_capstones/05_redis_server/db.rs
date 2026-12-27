//! The keys and the commands.

use crate::resp::Reply;
use bytes::Bytes;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Text(Bytes),
    List(Vec<Bytes>),
}

#[derive(Debug)]
struct Entry {
    value: Value,
    /// From this moment on the key does not exist any more.
    expires_at: Option<Duration>,
}

#[derive(Debug, Default)]
pub struct Db {
    entries: HashMap<Bytes, Entry>,
}

pub const WRONG_TYPE: &str = "WRONGTYPE Operation against a key holding the wrong kind of value";
pub const NOT_A_NUMBER: &str = "ERR value is not an integer or out of range";
pub const SYNTAX: &str = "ERR syntax error";

impl Db {
    /// Number of stored keys. Expired ones may still be among them.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Runs one command. `args` has the name in front and is never empty.
    ///
    ///     PING [text]                  PONG, or the text
    ///     ECHO text
    ///     SET key value [EX s | PX ms] [NX | XX]
    ///                                  OK. An old expiry is removed. NX: only if
    ///                                  the key is new, XX: only if it exists, or
    ///                                  else Nil and nothing changes
    ///     GET key                      the value or Nil
    ///     DEL key...   EXISTS key...   how many of them existed
    ///     INCR key     INCRBY key n    the new number, a missing key counts as 0,
    ///                                  the expiry stays
    ///     EXPIRE key s                 1, or 0 if there is no such key. With 0 or
    ///                                  a negative time the key is deleted
    ///     TTL key      PTTL key        remaining time in s (rounded up) or in ms,
    ///                                  -1 without an expiry, -2 without a key
    ///     RPUSH key value...           the new length of the list
    ///     LRANGE key start stop        both included, -1 is the last one, indices
    ///                                  outside of the list are no error
    ///
    /// Names and options work in upper and lower case. Errors: WRONG_TYPE,
    /// NOT_A_NUMBER (also when INCR overflows), SYNTAX for bad options,
    /// "ERR invalid expire time" for EX or PX below 1,
    /// "ERR unknown command 'foo'" and
    /// "ERR wrong number of arguments for 'get' command" (lower case).
    pub fn execute(&mut self, now: Duration, args: &[Bytes]) -> Reply {
        let _ = (WRONG_TYPE, NOT_A_NUMBER, SYNTAX);
        todo!("execute {args:?} at {now:?}")
    }
}
