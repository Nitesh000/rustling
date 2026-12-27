// options: Maybe a seat (one possible solution)

/// Index of the first free seat. `true` means that a seat is taken.
pub fn first_free(taken: &[bool]) -> Option<usize> {
    for (i, &is_taken) in taken.iter().enumerate() {
        if !is_taken {
            return Some(i);
        }
    }
    None
}

/// "seat 1" for the first free seat, or "sold out". People count seats from 1.
pub fn seat_label(taken: &[bool]) -> String {
    match first_free(taken) {
        Some(i) => format!("seat {}", i + 1),
        None => "sold out".to_string(),
    }
}

/// The first letter of the middle name. Many people have no middle name, and
/// some web forms send an empty text.
pub fn middle_initial(middle_name: Option<&str>) -> Option<char> {
    // `map` would give Option<Option<char>>, because `next` returns an Option
    // too. `and_then` is made for this: a step that may also find nothing.
    middle_name.and_then(|name| name.chars().next())
}
