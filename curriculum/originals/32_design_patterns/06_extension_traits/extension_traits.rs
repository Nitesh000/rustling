// extension_traits: New methods for foreign types
//
// You can't add a method to `str`, because it belongs to the standard library.
// But you can write a trait of your own and implement it for `str`:
//
//     pub trait Shout {
//         fn shout(&self) -> String;
//     }
//     impl Shout for str {
//         fn shout(&self) -> String { self.to_uppercase() }
//     }
//     "hey".shout()      // works wherever the trait is imported with `use`
//
// With a blanket impl, `impl<I: Iterator> MyTrait for I`, every iterator gets
// the method. `itertools`, `futures` and `anyhow` (`.context()`) work this way.
//
// YOUR TASK: write the methods and implement the traits. The tests call them on
// strings, on all kinds of iterators, and on results with any error type.
//
// Check it:  cargo run -- check extension_traits
// Stuck?     cargo run -- hint extension_traits

use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

pub trait StrExt {
    /// At most `max` characters. If something had to go, the last of them is
    /// `…`. So "Hello" with 4 becomes "Hel…".
    fn shorten(&self, max: usize) -> String;
}

// TODO: impl StrExt for str

pub trait IteratorExt: Iterator {
    /// Counts the items that have the same key.
    fn count_by<K, F>(self, key: F) -> HashMap<K, usize>
    where
        Self: Sized,
        K: Eq + Hash,
        F: FnMut(&Self::Item) -> K,
    {
        // TODO: a default method, so the impl can stay empty.
        let _ = key;
        todo!()
    }
}

// TODO: impl IteratorExt for every iterator

pub trait ResultExt<T> {
    /// The value, or `None` after adding a line such as `load user: not found`
    /// to the log.
    fn ok_or_log(self, log: &mut Vec<String>, action: &str) -> Option<T>;
}

// TODO: impl ResultExt for every Result whose error can be shown with {}
