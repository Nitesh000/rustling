// longest: Where does this reference come from?
//
// A function that returns a reference must say where it comes from. With one
// reference going in, the answer is clear. With two, Rust asks you to name the
// connection with a lifetime:
//
//     fn pick<'a>(first: &'a str, note: &str) -> &'a str { first }
//
// Read it as: "the result borrows from `first`, and not from `note`". So the
// caller has to keep `first` alive while the result is in use, but may throw
// `note` away. A lifetime changes nothing about how long a value lives. It
// only describes it, so that the compiler can check both sides.
//
// Don't put the same `'a` everywhere until the error disappears. That tells
// the callers about connections that don't exist.
//
// YOUR TASK: add the lifetimes. The tests in tests.rs show what callers want
// to do. The bodies of the functions are right.
//
// Check it:  cargo run -- check longest
// Stuck?     cargo run -- hint longest

/// The longer text of the two, or the first one if they are equally long.
pub fn longest(a: &str, b: &str) -> &str {
    if b.len() > a.len() { b } else { a }
}

/// The first line that starts with `prefix`.
pub fn find_line(text: &str, prefix: &str) -> Option<&str> {
    for line in text.lines() {
        if line.starts_with(prefix) {
            return Some(line);
        }
    }
    None
}

/// The shortest word of a list. `if_empty` is the result for an empty list.
pub fn shortest_word(words: &[&str], if_empty: &str) -> &str {
    let mut best: Option<&str> = None;
    for word in words {
        if best.is_none_or(|b| word.len() < b.len()) {
            best = Some(word);
        }
    }
    best.unwrap_or(if_empty)
}
