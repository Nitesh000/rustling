// cow_text: Copy only if you must
//
// A web server cleans every comment before it shows it. 99 of 100 comments are
// clean already, but this code copies all of them, several times. Memory on the
// heap is not free, and here it is wasted.
//
// `Cow` ("clone on write") is a pointer with two forms:
//
//     Cow::Borrowed(&'a str)    we only point to somebody else's text
//     Cow::Owned(String)        we had to make a new one
//
// Both can be used like a `&str`, so the caller doesn't have to care.
//
// YOUR TASK: the results are right. Make the functions return `Cow::Borrowed`
// whenever the text stays as it is. In `clean`, a text that needs only one of
// the two repairs should not be copied by the other one.
//
// Check it:  cargo run -- check cow_text
// Stuck?     cargo run -- hint cow_text

use std::borrow::Cow;

/// Replaces the characters that have a meaning in HTML. Without this, a comment
/// could put a program into our page.
pub fn escape_html(text: &str) -> Cow<'_, str> {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// Makes one space out of several.
pub fn single_spaces(text: &str) -> Cow<'_, str> {
    let mut out = text.to_string();
    while out.contains("  ") {
        out = out.replace("  ", " ");
    }
    Cow::Owned(out)
}

/// Does both.
pub fn clean(text: &str) -> Cow<'_, str> {
    let text = single_spaces(text);
    Cow::Owned(escape_html(&text).to_string())
}
