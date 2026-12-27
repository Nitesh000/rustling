// associated_types: The implementation picks the type
//
// `Add` has the line `type Output`. That is an associated type: a type that is
// chosen once by every implementation, and not by the caller.
//
//     trait Decoder { type Item; fn decode(...) -> Result<Self::Item, ...>; }
//
//     impl Decoder for Numbers { type Item = i64; ... }
//
// Generic code can then talk about "whatever this decoder makes":
//
//     fn first<D: Decoder>(decoder: &D, line: &str) -> Option<D::Item>
//
// Compare: `trait Decoder<Item>` would allow many versions for the same type,
// and the caller would have to say which one is meant.
//
// YOUR TASK: implement `Decoder` for `Pairs`, and write `decode_lines`.
//
// Check it:  cargo run -- check associated_types
// Stuck?     cargo run -- hint associated_types

use std::num::ParseIntError;

/// Turns one line of text into a value.
pub trait Decoder {
    type Item;
    type Error;

    fn decode(&self, line: &str) -> Result<Self::Item, Self::Error>;
}

/// Decodes "42" into 42.
pub struct Numbers;

impl Decoder for Numbers {
    type Item = i64;
    type Error = ParseIntError;

    fn decode(&self, line: &str) -> Result<i64, ParseIntError> {
        line.trim().parse()
    }
}

/// Decodes "name = Ada" into ("name", "Ada"), both as `String`. The separator
/// is a field, so it can be '=' or ':' for example. Only the first separator
/// counts, and spaces around both parts are removed.
pub struct Pairs {
    pub separator: char,
}

#[derive(Debug, PartialEq)]
pub struct NoSeparator;

// TODO: impl Decoder for Pairs. The error is `NoSeparator`.

/// A problem, and the number of the line that has it. Lines start at 1.
#[derive(Debug, PartialEq)]
pub struct LineError<E> {
    pub line: usize,
    pub error: E,
}

/// Decodes every line with `decoder`. Lines without any text are skipped, but
/// they count for the line numbers. Stops at the first error.
// TODO: this only works for `Numbers`. Make it work for every decoder.
pub fn decode_lines(decoder: &Numbers, text: &str) -> Result<Vec<i64>, LineError<ParseIntError>> {
    todo!("decode {text:?}, starting with {:?}", decoder.decode(text))
}
