// trait_bounds: What must T be able to do?
//
// Inside a generic function, Rust only allows what every `T` can do. That is
// nearly nothing: not comparing, not printing, not copying. A bound asks for
// more:
//
//     fn show<T: Display>(value: T) -> String { value.to_string() }
//
//     fn show_all<K, V>(map: &HashMap<K, V>) -> String
//     where
//         K: Display,             // the same thing, easier to read when long
//         V: Display + Clone,
//
// Every bound is a condition for the callers. So ask for what you use, and for
// nothing more. For example, `f64` has PartialOrd but not Ord, and many types
// have no Clone.
//
// YOUR TASK: add the bounds that are missing. The code inside the functions is
// fine.
//
// Check it:  cargo run -- check trait_bounds
// Stuck?     cargo run -- hint trait_bounds

use std::collections::HashMap;

/// Returns the largest element, or `None` for an empty list.
pub fn largest<T>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// Counts how often every element occurs.
pub fn count<T>(items: Vec<T>) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

/// A measurement with a warning level.
pub struct Reading<T> {
    pub value: T,
    pub limit: T,
}

impl<T> Reading<T> {
    /// Every reading can be taken apart, whatever `T` is.
    pub fn into_value(self) -> T {
        self.value
    }

    /// "ok: 20", or "WARNING: 95 is over 90".
    pub fn report(&self) -> String {
        if self.value > self.limit {
            format!("WARNING: {} is over {}", self.value, self.limit)
        } else {
            format!("ok: {}", self.value)
        }
    }
}
