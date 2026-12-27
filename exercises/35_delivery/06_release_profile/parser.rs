//! Helpers for the tests. You don't need to change this.

pub use toml::{Table, Value};

pub fn parse(text: &str) -> Table {
    text.parse().unwrap_or_else(|e| panic!("profile.toml is not valid TOML:\n{e}"))
}

/// A setting of a profile. As Cargo does it, a profile takes what it doesn't
/// say from the one in `inherits`.
pub fn setting(file: &Table, profile: &str, key: &str) -> Option<Value> {
    let table = file.get("profile")?.get(profile)?;
    if let Some(value) = table.get(key) {
        return Some(value.clone());
    }
    setting(file, table.get("inherits")?.as_str()?, key)
}
