//! Short codes: six characters out of 0-9, A-Z and a-z.

pub const ALPHABET: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// There are 62^6 different codes, more than 56 billion.
pub const CODES: u64 = 62_u64.pow(6);

/// Shares no divisor with `CODES`. So `id * FACTOR % CODES` is different for
/// every id below `CODES`, and neighbours get very different codes.
const FACTOR: u64 = 34_567_891_011;

/// The code for the link with this database id: `id * FACTOR % CODES`, written
/// with six digits in base 62. The digits are the characters of `ALPHABET`, and
/// zeros fill up the front.
///
/// If we wrote the id itself, the codes would be 000001, 000002, 000003, and
/// anybody could walk through all links. (It is still no secret: do not use it
/// to protect something.)
pub fn code_for(id: u64) -> String {
    todo!("the code of {id}, with {FACTOR} and {}", ALPHABET.len())
}

/// People may choose 3 to 32 letters, digits, `-` and `_`. The word "links" is
/// not possible, because it is one of our own routes.
pub fn is_valid_alias(alias: &str) -> bool {
    todo!("check {alias}")
}
