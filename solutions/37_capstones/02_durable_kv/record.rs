//! One record of the log. All numbers are little-endian u32:
//!
//!     length of the payload | crc32 of the payload | crc32 of these 8 bytes
//!     payload: 1 byte (1 = set, 2 = delete) | length of the key | key | value
//!
//! Why a checksum for the header? Without it a damaged length in the middle of
//! the log could claim "400 MB follow". That looks like an unfinished record at
//! the end, and we would cut off everything behind it.

#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    Set { key: String, value: Vec<u8> },
    Delete { key: String },
}

pub const HEADER: usize = 12;

#[derive(Debug, PartialEq)]
pub enum Decoded {
    /// `size` is the length of header and payload together.
    Record { record: Record, size: usize },
    /// The bytes end before the record does.
    Incomplete,
}

#[derive(Debug, PartialEq)]
pub enum CorruptRecord {
    /// The checksum of the header is wrong, so nobody knows how long it is.
    Header,
    /// The header is good, but the payload does not match its checksum or makes
    /// no sense. `size` as above.
    Payload { size: usize },
}

pub fn encode(record: &Record) -> Vec<u8> {
    let (kind, key, value) = match record {
        Record::Set { key, value } => (1, key, value.as_slice()),
        Record::Delete { key } => (2, key, &[][..]),
    };
    let mut payload = vec![kind];
    payload.extend((key.len() as u32).to_le_bytes());
    payload.extend(key.as_bytes());
    payload.extend(value);

    let mut out = Vec::with_capacity(HEADER + payload.len());
    out.extend((payload.len() as u32).to_le_bytes());
    out.extend(crc32fast::hash(&payload).to_le_bytes());
    out.extend(crc32fast::hash(&out).to_le_bytes());
    out.extend(payload);
    out
}

/// Decodes the record at the start of `bytes`. Never panics, whatever they are.
pub fn decode(bytes: &[u8]) -> Result<Decoded, CorruptRecord> {
    let Some(header) = bytes.first_chunk::<HEADER>() else {
        return Ok(Decoded::Incomplete);
    };
    if number(header, 8) != Some(crc32fast::hash(&header[..8])) {
        return Err(CorruptRecord::Header);
    }
    let len = number(header, 0).ok_or(CorruptRecord::Header)? as usize;
    let size = HEADER + len;
    let Some(payload) = bytes.get(HEADER..size) else {
        return Ok(Decoded::Incomplete);
    };
    if number(header, 4) != Some(crc32fast::hash(payload)) {
        return Err(CorruptRecord::Payload { size });
    }
    let record = parse(payload).ok_or(CorruptRecord::Payload { size })?;
    Ok(Decoded::Record { record, size })
}

fn number(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(*bytes.get(at..)?.first_chunk()?))
}

fn parse(payload: &[u8]) -> Option<Record> {
    let kind = *payload.first()?;
    let key_len = number(payload, 1)? as usize;
    let (key, value) = payload.get(5..)?.split_at_checked(key_len)?;
    let key = String::from_utf8(key.to_vec()).ok()?;
    match kind {
        1 => Some(Record::Set {
            key,
            value: value.to_vec(),
        }),
        2 => Some(Record::Delete { key }),
        _ => None,
    }
}
