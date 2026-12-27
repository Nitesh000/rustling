// This file is finished. The derive macro is in macros/lib.rs.

use std::collections::HashMap;

/// The derive macro. It may have the same name as the trait, because macros and
/// traits live in different namespaces. `serde` does the same.
pub use derive_macro_macros::FromPairs;

/// Creates a value from text pairs, such as the settings in a file.
pub trait FromPairs: Sized {
    fn from_pairs(pairs: &HashMap<String, String>) -> Result<Self, PairError>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum PairError {
    Missing { key: &'static str },
    Invalid { key: &'static str, value: String },
}

/// Finds and parses one value. The generated code calls this for each field.
/// The more work a normal function does, the simpler the macro stays.
pub fn field<T: std::str::FromStr>(
    pairs: &HashMap<String, String>,
    key: &'static str,
) -> Result<T, PairError> {
    let value = pairs.get(key).ok_or(PairError::Missing { key })?;
    value.parse().map_err(|_| PairError::Invalid { key, value: value.clone() })
}
