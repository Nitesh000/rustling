// associated_types: The implementation picks the type (one possible solution)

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

impl Decoder for Pairs {
    type Item = (String, String);
    type Error = NoSeparator;

    fn decode(&self, line: &str) -> Result<Self::Item, Self::Error> {
        // `split_once` cuts at the first separator only.
        let (name, value) = line.split_once(self.separator).ok_or(NoSeparator)?;
        Ok((name.trim().to_string(), value.trim().to_string()))
    }
}

/// A problem, and the number of the line that has it. Lines start at 1.
#[derive(Debug, PartialEq)]
pub struct LineError<E> {
    pub line: usize,
    pub error: E,
}

/// Decodes every line with `decoder`. Lines without any text are skipped, but
/// they count for the line numbers. Stops at the first error.
// One type parameter is enough. Both result types follow from `D`.
pub fn decode_lines<D: Decoder>(decoder: &D, text: &str) -> Result<Vec<D::Item>, LineError<D::Error>> {
    let mut items = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match decoder.decode(line) {
            Ok(item) => items.push(item),
            Err(error) => return Err(LineError { line: index + 1, error }),
        }
    }
    Ok(items)
}
