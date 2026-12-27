// clones: A real copy, and what it costs
//
// `.clone()` makes a full copy: new memory, and all the text copied into it.
// Afterwards there are two values with two owners, and changing one doesn't
// change the other:
//
//     let a = String::from("tea");
//     let b = a.clone();        // both are usable
//
// Beginners often add `.clone()` until the compiler is quiet. It works, but it
// hides the real question: does anybody still need the first value? If not, just
// move it. That costs almost nothing, even for a text as long as a book.
//
// YOUR TASK: the first two functions give the right results, but they copy more
// than they need. Remove every copy that isn't necessary. Then write the third
// function, with as few copies as possible. The tests check where the text is in
// memory, so they notice a copy.
//
// Check it:  cargo run -- check clones
// Stuck?     cargo run -- hint clones

/// Adds an exclamation mark.
pub fn shout(text: String) -> String {
    let mut loud = text.clone();
    loud.push('!');
    loud
}

/// A new member needs the name twice: on the badge and in the member list.
pub fn badge_and_list_entry(name: String) -> (String, String) {
    let badge = name.clone();
    let list_entry = name.clone();
    (badge, list_entry)
}

/// Returns the text as it was, and a second one with " (edited)" at the end.
pub fn before_and_after(text: String) -> (String, String) {
    // TODO
    todo!("return {text} twice, one of them edited")
}
