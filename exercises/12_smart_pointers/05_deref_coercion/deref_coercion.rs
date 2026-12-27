// deref_coercion: Your own smart pointer
//
// Why can you call `len()` on a `Box<String>`? Because of the trait `Deref`. It
// says how to get from the pointer to the value inside. Rust uses it for `*x`,
// for method calls, and to turn references into others: `&Box<String>` becomes
// `&String`, and that becomes `&str`.
//
//     impl Deref for Wrapper {
//         type Target = String;
//         fn deref(&self) -> &String { &self.0 }
//     }
//
// `DerefMut` does the same for changes. Rust chooses it only if you really need
// a `&mut`. A text editor can use that to notice if a document has to be saved.
//
// YOUR TASK: implement `Deref` and `DerefMut` for `Tracked`, so that every
// access for writing sets `changed`. Then write `save_if_changed`.
//
// Check it:  cargo run -- check deref_coercion
// Stuck?     cargo run -- hint deref_coercion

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

// TODO: Deref and DerefMut

pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Adds a copy of the document to `disk` if it has changed since it was saved
/// the last time. Returns true if it was saved now.
pub fn save_if_changed(document: &mut Tracked<String>, disk: &mut Vec<String>) -> bool {
    todo!("changed: {}, saved so far: {}", document.changed, disk.len())
}
