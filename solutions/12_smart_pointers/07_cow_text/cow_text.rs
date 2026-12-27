// cow_text: Copy only if you must (one possible solution)

use std::borrow::Cow;

/// Replaces the characters that have a meaning in HTML. Without this, a comment
/// could put a program into our page.
pub fn escape_html(text: &str) -> Cow<'_, str> {
    // Most texts end here. Looking is much cheaper than copying.
    if !text.contains(['&', '<', '>']) {
        return Cow::Borrowed(text);
    }
    // Room for the text and a few replacements, so that it rarely has to grow.
    let mut out = String::with_capacity(text.len() + 16);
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
    if !text.contains("  ") {
        return Cow::Borrowed(text);
    }
    // One walk through the text, instead of a new text for every round.
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c != ' ' || !out.ends_with(' ') {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

/// Does both.
pub fn clean(text: &str) -> Cow<'_, str> {
    match single_spaces(text) {
        // Still the text of the caller, so the result may point to it.
        Cow::Borrowed(text) => escape_html(text),
        // `text` is our own String now, and it ends in this function. A result
        // that points to it can't leave. So we return the String itself if it
        // is fine, or the new one.
        Cow::Owned(text) => match escape_html(&text) {
            Cow::Borrowed(_) => Cow::Owned(text),
            Cow::Owned(escaped) => Cow::Owned(escaped),
        },
    }
}
