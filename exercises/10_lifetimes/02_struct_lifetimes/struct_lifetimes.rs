// struct_lifetimes: A struct that borrows
//
// A struct can hold a reference instead of its own copy. Then it needs a
// lifetime, which says: "I am only usable while that text is alive".
//
//     struct Title<'a> { text: &'a str }
//
//     impl<'a> Title<'a> {
//         fn short(&self) -> &'a str { ... }
//     }
//
// The result of a method needs some care. `-> &str` means "borrowed from
// `self`", so it can't be used longer than the struct. `-> &'a str` means
// "borrowed from the text". That is often what callers need, because small
// structs like this one come and go while the text stays.
//
// YOUR TASK: add the lifetimes, so that the struct and the tests compile. The
// code inside the functions is right.
//
// Check it:  cargo run -- check struct_lifetimes
// Stuck?     cargo run -- hint struct_lifetimes

/// A place in a text where a search word was found.
pub struct Match {
    text: &str,
    start: usize,
    end: usize,
}

impl Match {
    /// Finds the first place where `word` is in `text`.
    pub fn find(text: &str, word: &str) -> Option<Match> {
        let start = text.find(word)?;
        Some(Match { text, start, end: start + word.len() })
    }

    /// Everything before the word.
    pub fn before(&self) -> &str {
        &self.text[..self.start]
    }

    /// Everything after the word.
    pub fn after(&self) -> &str {
        &self.text[self.end..]
    }

    /// The text with stars around the word: "a *big* house".
    pub fn marked(&self) -> String {
        format!("{}*{}*{}", self.before(), &self.text[self.start..self.end], self.after())
    }
}
