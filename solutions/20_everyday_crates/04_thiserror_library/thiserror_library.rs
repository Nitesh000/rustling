// thiserror_library: Errors for a library (one possible solution)

use std::collections::BTreeMap;
use std::io;
use std::num::ParseIntError;
use std::path::{Path, PathBuf};
use std::string::FromUtf8Error;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive] // we may add variants later without breaking anybody
pub enum PriceError {
    // No `#[from] io::Error` here: `?` would then lose the path.
    // `path` has no Display, so the message calls a method of the field.
    #[error("can't open the price list {}", path.display())]
    Open { path: PathBuf, source: io::Error },
    #[error("the price list isn't valid UTF-8")]
    Encoding(#[from] FromUtf8Error),
    // `{text:?}` adds the quotes, and makes strange characters visible.
    #[error("line {line}: the price {text:?} isn't a number")]
    BadPrice { line: usize, text: String, source: ParseIntError },
    #[error("line {line}: there is no price")]
    NoPrice { line: usize },
    #[error("the product {0:?} appears twice")]
    Duplicate(String),
}

/// Reads a file with lines like `green tea 499`.
pub fn load(path: &Path) -> Result<BTreeMap<String, u32>, PriceError> {
    let bytes = std::fs::read(path).map_err(|source| PriceError::Open { path: path.into(), source })?;
    parse(bytes)
}

pub fn parse(bytes: Vec<u8>) -> Result<BTreeMap<String, u32>, PriceError> {
    let text = String::from_utf8(bytes)?;
    let mut prices = BTreeMap::new();
    for (i, row) in text.lines().enumerate() {
        let line = i + 1;
        let (name, price) = row.rsplit_once(' ').ok_or(PriceError::NoPrice { line })?;
        let price =
            price.parse().map_err(|source| PriceError::BadPrice { line, text: price.into(), source })?;
        if prices.insert(name.to_string(), price).is_some() {
            return Err(PriceError::Duplicate(name.into()));
        }
    }
    Ok(prices)
}
