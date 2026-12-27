// elision_quiz: What Rust fills in for you
//
// You rarely write lifetimes, because Rust fills them in. This is called
// "elision", and there are only three rules:
//
// 1. Every reference that goes in gets a lifetime of its own.
// 2. If exactly one lifetime goes in, all references that come out get it.
// 3. If there is `&self` or `&mut self`, its lifetime is used for all
//    references that come out.
//
// If no rule helps, it is an error, and you have to write lifetimes. Rust
// looks only at the signature. It never looks into the body to guess.
//
// YOUR TASK: read the code in the comments and answer without a compiler.
// Replace each `Todo`. The answers are `Compiles` and `Error` for questions
// about code, and `Self_`, `Text` and `Prefix` for "borrows from what?".
//
// Check it:  cargo run -- check elision_quiz
// Stuck?     cargo run -- hint elision_quiz

#[derive(Debug, PartialEq)]
pub enum Answer {
    Todo,
    Compiles,
    Error,
    Self_,
    Text,
    Prefix,
}
use Answer::*;

// fn first_char(text: &str) -> &str { &text[..1] }
pub const Q1: Answer = Todo;

// fn pick(text: &str, prefix: &str) -> &str { text }
pub const Q2: Answer = Todo;

// fn same_length(text: &str, prefix: &str) -> bool { text.len() == prefix.len() }
pub const Q3: Answer = Todo;

// fn greeting() -> &str { "hello" }
pub const Q4: Answer = Todo;

// struct Book { title: String }
//
// impl Book {
//     fn title(&self, prefix: &str) -> &str {
//         self.title.strip_prefix(prefix).unwrap_or(&self.title)
//     }
// }
//
// What does Rust think the result borrows from?
pub const Q5: Answer = Todo;

// impl Book {
//     fn or_other(&self, text: &str) -> &str {
//         if self.title.is_empty() { text } else { &self.title }
//     }
// }
pub const Q6: Answer = Todo;

// struct Reader<'a> { text: &'a str }
//
// impl<'a> Reader<'a> {
//     fn all(&self) -> &str { self.text }
// }
//
// fn read(text: &str) -> &str {
//     let reader = Reader { text };
//     reader.all()
// }
pub const Q7: Answer = Todo;

// The same, but with `fn all(&self) -> &'a str { self.text }`
pub const Q8: Answer = Todo;

// fn cut<'a>(text: &'a str, prefix: &str) -> &'a str {
//     text.strip_prefix(prefix).unwrap_or(text)
// }
//
// What does the result borrow from?
pub const Q9: Answer = Todo;
