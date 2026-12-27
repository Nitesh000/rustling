// extension_traits: New methods for foreign types (one possible solution)

use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

pub trait StrExt {
    /// At most `max` characters. If something had to go, the last of them is
    /// `…`. So "Hello" with 4 becomes "Hel…".
    fn shorten(&self, max: usize) -> String;
}

impl StrExt for str {
    fn shorten(&self, max: usize) -> String {
        // Characters, not bytes: `&self[..max]` panics in the middle of an `é`.
        if self.chars().count() <= max {
            return self.to_string();
        }
        let Some(keep) = max.checked_sub(1) else {
            return String::new(); // not even the `…` has room
        };
        self.chars().take(keep).chain(['…']).collect()
    }
}

pub trait IteratorExt: Iterator {
    /// Counts the items that have the same key.
    fn count_by<K, F>(self, mut key: F) -> HashMap<K, usize>
    where
        Self: Sized,
        K: Eq + Hash,
        F: FnMut(&Self::Item) -> K,
    {
        let mut counts = HashMap::new();
        for item in self {
            *counts.entry(key(&item)).or_insert(0) += 1;
        }
        counts
    }
}

// `?Sized` also allows `dyn Iterator`.
impl<I: Iterator + ?Sized> IteratorExt for I {}

pub trait ResultExt<T> {
    /// The value, or `None` after adding a line such as `load user: not found`
    /// to the log.
    fn ok_or_log(self, log: &mut Vec<String>, action: &str) -> Option<T>;
}

impl<T, E: Display> ResultExt<T> for Result<T, E> {
    fn ok_or_log(self, log: &mut Vec<String>, action: &str) -> Option<T> {
        self.inspect_err(|error| log.push(format!("{action}: {error}"))).ok()
    }
}
