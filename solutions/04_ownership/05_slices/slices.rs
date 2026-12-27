// slices: Borrow a part (one possible solution)

/// The part before the first space, or the whole text if it has no space.
pub fn first_word(text: &str) -> &str {
    &text[..space_position(text)]
}

/// The part after the first space, or "" if the text has no space.
pub fn after_first_word(text: &str) -> &str {
    let end = space_position(text);
    if end == text.len() {
        // There is no space to skip. `end + 1` would be outside of the text.
        return "";
    }
    &text[end + 1..]
}

/// The list without its first and its last number. If nothing is left, it is an
/// empty list. (Judges in sports do this with the points.)
pub fn without_ends(points: &[i32]) -> &[i32] {
    // For an empty list, `points.len() - 1` would go below zero and crash.
    if points.len() < 2 {
        return &[];
    }
    &points[1..points.len() - 1]
}

/// The position of the first space. If there is none, it is the length of the
/// text. This one is ready to use.
fn space_position(text: &str) -> usize {
    text.find(' ').unwrap_or(text.len())
}
