// unicode_text: Not every letter is one byte
//
// A `String` stores text as UTF-8. Letters like `a` take one byte, `é` takes
// two, `語` three, and `🦀` four. So there are two ways to measure a text:
//
//     "crème".len()                // 6 bytes
//     "crème".chars().count()      // 5 characters
//     "crème".char_indices()       // (0, 'c') (1, 'r') (2, 'è') (4, 'm') ...
//
// Positions in a slice like `&text[0..3]` are bytes. If one of them lies in
// the middle of a character, the program crashes. (Some things that look like
// one letter are several `char`s, but that doesn't matter here.)
//
// YOUR TASK: all of this worked during development in English. Then users from
// other countries came. Repair the three functions.
//
// Check it:  cargo run -- check unicode_text
// Stuck?     cargo run -- hint unicode_text

/// A user name needs 3 to 10 characters.
pub fn is_valid_name(name: &str) -> bool {
    (3..=10).contains(&name.len())
}

/// The first `max` characters of a text, followed by "…" if something was
/// cut off.
pub fn preview(text: &str, max: usize) -> String {
    if text.len() <= max {
        text.to_string()
    } else {
        format!("{}…", &text[..max])
    }
}

/// The text with a big first letter: "émile" becomes "Émile".
pub fn capitalize(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let first = text[..1].to_uppercase();
    let rest = &text[1..];
    format!("{first}{rest}")
}
