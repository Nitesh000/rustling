// deref_coercion: Your own smart pointer (one possible solution)

use std::ops::{Deref, DerefMut};

pub struct Tracked<T> {
    value: T,
    changed: bool,
}

impl<T> Tracked<T> {
    /// A new value counts as saved.
    pub fn new(value: T) -> Tracked<T> {
        Tracked { value, changed: false }
    }

    // These are functions and not methods, just like `Rc::strong_count`. So
    // they can't hide a method of the value inside.
    pub fn is_changed(this: &Tracked<T>) -> bool {
        this.changed
    }

    pub fn mark_saved(this: &mut Tracked<T>) {
        this.changed = false;
    }
}

impl<T> Deref for Tracked<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

// `Target` comes from `Deref`, so both always lead to the same type.
impl<T> DerefMut for Tracked<T> {
    fn deref_mut(&mut self) -> &mut T {
        // We can't see what the caller does with the `&mut`. So we assume a
        // change. Saving once too often is better than losing work.
        self.changed = true;
        &mut self.value
    }
}

pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Adds a copy of the document to `disk` if it has changed since it was saved
/// the last time. Returns true if it was saved now.
pub fn save_if_changed(document: &mut Tracked<String>, disk: &mut Vec<String>) -> bool {
    if !Tracked::is_changed(document) {
        return false;
    }
    // `clone` only needs `&self`, so this goes through `deref` and not
    // through `deref_mut`.
    disk.push(document.clone());
    Tracked::mark_saved(document);
    true
}
