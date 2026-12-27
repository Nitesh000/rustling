// unicode_text: Not every letter is one byte (one possible solution)

/// A user name needs 3 to 10 characters.
pub fn is_valid_name(name: &str) -> bool {
    (3..=10).contains(&name.chars().count())
}

/// The first `max` characters of a text, followed by "…" if something was
/// cut off.
pub fn preview(text: &str, max: usize) -> String {
    // The character number `max` (from 0) is the first one that we cut off,
    // and its byte position is always a legal place to cut. If there is no
    // such character, the text is short enough.
    match text.char_indices().nth(max) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

/// The text with a big first letter: "émile" becomes "Émile".
pub fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    // `to_uppercase` can return more than one character: 'ß' becomes "SS".
    // `chars.as_str()` is the part of the text that we haven't read yet.
    format!("{}{}", first.to_uppercase(), chars.as_str())
}
