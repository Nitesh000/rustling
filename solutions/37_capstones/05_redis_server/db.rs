//! The keys and the commands.

use crate::resp::Reply;
use bytes::Bytes;
use std::collections::HashMap;
use std::collections::hash_map::Entry as Slot;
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

fn error(text: &str) -> Reply {
    Reply::Error(text.to_string())
}

fn number(bytes: &[u8]) -> Result<i64, Reply> {
    let text = std::str::from_utf8(bytes).ok();
    text.and_then(|t| t.parse().ok())
        .ok_or_else(|| error(NOT_A_NUMBER))
}

/// The moment `amount` seconds or milliseconds from now.
fn moment(now: Duration, amount: &[u8], unit: Duration) -> Result<Duration, Reply> {
    let n = number(amount)?;
    let time = u32::try_from(n)
        .ok()
        .filter(|n| *n > 0)
        .and_then(|n| unit.checked_mul(n));
    Ok(now + time.ok_or_else(|| error("ERR invalid expire time"))?)
}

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
        // `?` works with replies as errors, and here both become one.
        self.run(now, args).unwrap_or_else(|error| error)
    }

    fn run(&mut self, now: Duration, args: &[Bytes]) -> Result<Reply, Reply> {
        let name = String::from_utf8_lossy(&args[0]).to_uppercase();
        Ok(match (name.as_str(), &args[1..]) {
            ("PING", []) => Reply::Simple("PONG"),
            ("PING" | "ECHO", [text]) => Reply::Bulk(text.clone()),
            ("SET", [key, value, options @ ..]) => self.set(now, key, value, options)?,
            ("GET", [key]) => match self.live(now, key) {
                None => Reply::Nil,
                Some(Entry {
                    value: Value::Text(text),
                    ..
                }) => Reply::Bulk(text.clone()),
                Some(_) => return Err(error(WRONG_TYPE)),
            },
            ("DEL", keys @ [_, ..]) => self.count(keys, |db, key| {
                let existed = db.live(now, key).is_some();
                db.entries.remove(key);
                existed
            }),
            ("EXISTS", keys @ [_, ..]) => self.count(keys, |db, key| db.live(now, key).is_some()),
            ("INCR", [key]) => self.add(now, key, 1)?,
            ("INCRBY", [key, by]) => self.add(now, key, number(by)?)?,
            ("EXPIRE", [key, seconds]) => {
                let seconds = number(seconds)?;
                let Some(entry) = self.live(now, key) else {
                    return Ok(Reply::Int(0));
                };
                match u64::try_from(seconds) {
                    Ok(s) if s > 0 => {
                        entry.expires_at = now.checked_add(Duration::from_secs(s));
                    }
                    _ => {
                        self.entries.remove(key);
                    }
                }
                Reply::Int(1)
            }
            ("TTL", [key]) => self.ttl(now, key, 1000),
            ("PTTL", [key]) => self.ttl(now, key, 1),
            ("RPUSH", [key, values @ ..]) if !values.is_empty() => {
                if self.live(now, key).is_none() {
                    let entry = Entry {
                        value: Value::List(vec![]),
                        expires_at: None,
                    };
                    self.entries.insert(key.clone(), entry);
                }
                match self.live(now, key) {
                    Some(Entry {
                        value: Value::List(list),
                        ..
                    }) => {
                        list.extend_from_slice(values);
                        Reply::Int(list.len() as i64)
                    }
                    _ => return Err(error(WRONG_TYPE)),
                }
            }
            ("LRANGE", [key, start, stop]) => {
                let (start, stop) = (number(start)?, number(stop)?);
                let list = match self.live(now, key) {
                    None => &[][..],
                    Some(Entry {
                        value: Value::List(list),
                        ..
                    }) => &list[..],
                    Some(_) => return Err(error(WRONG_TYPE)),
                };
                let len = list.len() as i64;
                let index = |i: i64| if i < 0 { i.saturating_add(len) } else { i };
                let start = index(start).clamp(0, len) as usize;
                let end = index(stop).saturating_add(1).clamp(start as i64, len) as usize;
                Reply::Array(list[start..end].iter().cloned().map(Reply::Bulk).collect())
            }
            (
                "PING" | "ECHO" | "SET" | "GET" | "DEL" | "EXISTS" | "INCR" | "INCRBY" | "EXPIRE"
                | "TTL" | "PTTL" | "RPUSH" | "LRANGE",
                _,
            ) => {
                let name = name.to_lowercase();
                Reply::Error(format!(
                    "ERR wrong number of arguments for '{name}' command"
                ))
            }
            _ => {
                let name = String::from_utf8_lossy(&args[0]);
                Reply::Error(format!("ERR unknown command '{name}'"))
            }
        })
    }

    /// The entry of a key. The only way to look at one: it removes what has
    /// expired, so no command can forget the check. (The real server also
    /// searches for expired keys in the background, to free their memory.)
    fn live(&mut self, now: Duration, key: &Bytes) -> Option<&mut Entry> {
        match self.entries.entry(key.clone()) {
            Slot::Vacant(_) => None,
            Slot::Occupied(slot) if slot.get().expires_at.is_some_and(|end| now >= end) => {
                slot.remove();
                None
            }
            Slot::Occupied(slot) => Some(slot.into_mut()),
        }
    }

    fn count(&mut self, keys: &[Bytes], mut hit: impl FnMut(&mut Self, &Bytes) -> bool) -> Reply {
        Reply::Int(keys.iter().filter(|key| hit(self, key)).count() as i64)
    }

    fn set(
        &mut self,
        now: Duration,
        key: &Bytes,
        value: &Bytes,
        options: &[Bytes],
    ) -> Result<Reply, Reply> {
        let (mut expires_at, mut must_exist) = (None, None);
        let mut rest = options.iter();
        while let Some(option) = rest.next() {
            match option.to_ascii_uppercase().as_slice() {
                b"NX" if must_exist.is_none() => must_exist = Some(false),
                b"XX" if must_exist.is_none() => must_exist = Some(true),
                unit @ (b"EX" | b"PX") if expires_at.is_none() => {
                    let unit = Duration::from_millis(if unit == b"EX" { 1000 } else { 1 });
                    let amount = rest.next().ok_or_else(|| error(SYNTAX))?;
                    expires_at = Some(moment(now, amount, unit)?);
                }
                _ => return Err(error(SYNTAX)),
            }
        }
        if must_exist.is_some_and(|must| must != self.live(now, key).is_some()) {
            return Ok(Reply::Nil);
        }
        // A small slice of a big input buffer would keep the whole buffer
        // alive, so what we store is a copy.
        let entry = Entry {
            value: Value::Text(Bytes::copy_from_slice(value)),
            expires_at,
        };
        self.entries.insert(Bytes::copy_from_slice(key), entry);
        Ok(Reply::Simple("OK"))
    }

    fn add(&mut self, now: Duration, key: &Bytes, by: i64) -> Result<Reply, Reply> {
        let old = match self.live(now, key) {
            None => 0,
            Some(Entry {
                value: Value::Text(text),
                ..
            }) => number(text)?,
            Some(_) => return Err(error(WRONG_TYPE)),
        };
        let new = old.checked_add(by).ok_or_else(|| error(NOT_A_NUMBER))?;
        let value = Value::Text(new.to_string().into());
        match self.live(now, key) {
            Some(entry) => entry.value = value,
            None => {
                self.entries.insert(
                    key.clone(),
                    Entry {
                        value,
                        expires_at: None,
                    },
                );
            }
        }
        Ok(Reply::Int(new))
    }

    fn ttl(&mut self, now: Duration, key: &Bytes, unit_ms: u128) -> Reply {
        Reply::Int(match self.live(now, key).map(|entry| entry.expires_at) {
            None => -2,
            Some(None) => -1,
            Some(Some(end)) => (end - now).as_millis().div_ceil(unit_ms) as i64,
        })
    }
}
