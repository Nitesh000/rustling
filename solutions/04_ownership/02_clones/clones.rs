// clones: A real copy, and what it costs (one possible solution)

/// Adds an exclamation mark.
pub fn shout(text: String) -> String {
    // The text was moved into this function. Nobody else has it, so we may
    // change it. All we need for that is a variable with `mut`.
    // (`mut text: String` in the parameter list does the same.)
    let mut loud = text;
    loud.push('!');
    loud
}

/// A new member needs the name twice: on the badge and in the member list.
pub fn badge_and_list_entry(name: String) -> (String, String) {
    // Two owners need two texts, so this clone is honest work. For the second
    // one we hand over the text that we already have.
    let badge = name.clone();
    let list_entry = name;
    (badge, list_entry)
}

/// Returns the text as it was, and a second one with " (edited)" at the end.
pub fn before_and_after(text: String) -> (String, String) {
    // The copy must be made before the change.
    let mut after = text.clone();
    after.push_str(" (edited)");
    (text, after)
}
