// trait_bounds: What must T be able to do? (one possible solution)

use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

/// Returns the largest element, or `None` for an empty list.
// `Ord` would work inside, but it would lock out f64.
pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// Counts how often every element occurs.
// These are the conditions that HashMap has for its keys.
pub fn count<T: Eq + Hash>(items: Vec<T>) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

/// A measurement with a warning level.
// No bounds on the struct: they would have to be repeated everywhere.
pub struct Reading<T> {
    pub value: T,
    pub limit: T,
}

impl<T> Reading<T> {
    /// Every reading can be taken apart, whatever `T` is.
    pub fn into_value(self) -> T {
        self.value
    }
}

// A second block, so that only `report` has conditions. You can also keep one
// block and write `where T: PartialOrd + Display` behind the method.
impl<T: PartialOrd + Display> Reading<T> {
    /// "ok: 20", or "WARNING: 95 is over 90".
    pub fn report(&self) -> String {
        if self.value > self.limit {
            format!("WARNING: {} is over {}", self.value, self.limit)
        } else {
            format!("ok: {}", self.value)
        }
    }
}
