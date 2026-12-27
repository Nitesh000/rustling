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
    todo!("encode {record:?}, checksums come from crc32fast::hash")
}

/// Decodes the record at the start of `bytes`. Never panics, whatever they are.
pub fn decode(bytes: &[u8]) -> Result<Decoded, CorruptRecord> {
    todo!("decode {bytes:?}")
}
