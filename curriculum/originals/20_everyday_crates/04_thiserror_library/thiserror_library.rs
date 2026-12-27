// thiserror_library: Errors for a library
//
// `anyhow` is great for applications. A library should do more: its callers
// want to `match` on what went wrong. That means an enum, and `thiserror`
// writes the boring parts (`Display`, `Error`, `From`) for you:
//
//     #[derive(Debug, thiserror::Error)]
//     pub enum FetchError {
//         #[error("no user with the id {0}")]
//         NoUser(u32),
//         #[error("the row {row} is broken")]
//         BadRow { row: usize, source: ParseIntError },
//         #[error("can't talk to the server")]
//         Network(#[from] io::Error),
//     }
//
// A field named `source`, or marked with `#[from]` or `#[source]`, is the
// cause. Programs that print errors walk along the causes. So don't repeat the
// text of the cause in your own message, or everything is printed twice.
//
// YOUR TASK: the functions are finished. Complete `PriceError`, so that it is a
// real error type with these messages:
//
//     can't open the price list prices.txt
//     the price list isn't valid UTF-8
//     line 3: the price "12x" isn't a number
//     line 4: there is no price
//     the product "tea" appears twice
//
// Check it:  cargo run -- check thiserror_library
// Stuck?     cargo run -- hint thiserror_library

use std::collections::BTreeMap;
use std::io;
use std::num::ParseIntError;
use std::path::{Path, PathBuf};
use std::string::FromUtf8Error;

// TODO
#[derive(Debug)]
#[non_exhaustive] // we may add variants later without breaking anybody
pub enum PriceError {
    Open { path: PathBuf, source: io::Error },
    Encoding(FromUtf8Error),
    BadPrice { line: usize, text: String, source: ParseIntError },
    NoPrice { line: usize },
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
