// longest: Where does this reference come from? (one possible solution)

/// The longer text of the two, or the first one if they are equally long.
// The result can be either one, so both get `'a`.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

/// The first line that starts with `prefix`.
// `prefix` is only compared. Without a name for it, callers may drop it early.
pub fn find_line<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    for line in text.lines() {
        if line.starts_with(prefix) {
            return Some(line);
        }
    }
    None
}

/// The shortest word of a list. `if_empty` is the result for an empty list.
// There are two kinds of references in `&[&'a str]`: the list and the words in
// it. The result is a word, so the list itself doesn't have to live on.
pub fn shortest_word<'a>(words: &[&'a str], if_empty: &'a str) -> &'a str {
    let mut best: Option<&str> = None;
    for word in words {
        if best.is_none_or(|b| word.len() < b.len()) {
            best = Some(word);
        }
    }
    best.unwrap_or(if_empty)
}
