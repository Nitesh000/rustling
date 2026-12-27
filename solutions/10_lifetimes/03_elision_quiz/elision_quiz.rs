// elision_quiz: What Rust fills in for you (one possible solution)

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
//
// Rule 2: one lifetime goes in, so the result gets it.
pub const Q1: Answer = Compiles;

// fn pick(text: &str, prefix: &str) -> &str { text }
//
// Two lifetimes go in and no rule chooses one. That the body returns `text`
// doesn't help, because Rust looks only at the signature.
pub const Q2: Answer = Error;

// fn same_length(text: &str, prefix: &str) -> bool { text.len() == prefix.len() }
//
// No reference comes out, so there is nothing to find out.
pub const Q3: Answer = Compiles;

// fn greeting() -> &str { "hello" }
//
// Nothing goes in, so there is no lifetime to use. Write `&'static str`.
pub const Q4: Answer = Error;

// struct Book { title: String }
//
// impl Book {
//     fn title(&self, prefix: &str) -> &str {
//         self.title.strip_prefix(prefix).unwrap_or(&self.title)
//     }
// }
//
// Rule 3: `&self` wins.
pub const Q5: Answer = Self_;

// impl Book {
//     fn or_other(&self, text: &str) -> &str {
//         if self.title.is_empty() { text } else { &self.title }
//     }
// }
//
// Rule 3 again: the signature promises a part of `self`, but the body may
// return `text`. The rules fill something in, and here it is wrong.
pub const Q6: Answer = Error;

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
//
// Rule 3 ties the result to `reader`, which is gone at the end of `read`.
pub const Q7: Answer = Error;

// The same, but with `fn all(&self) -> &'a str { self.text }`
//
// Now the result is tied to the text, which lives on.
pub const Q8: Answer = Compiles;

// fn cut<'a>(text: &'a str, prefix: &str) -> &'a str {
//     text.strip_prefix(prefix).unwrap_or(text)
// }
//
// The names say it: `'a` is on `text` and on the result.
pub const Q9: Answer = Text;
