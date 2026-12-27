// slices: Borrow a part
//
// A slice is a reference to a part of a text or a list. It copies nothing, it
// only knows where the part starts and how long it is:
//
//     let text = String::from("hello world");
//     let word: &str = &text[0..5];          // "hello"
//
//     let nums = [10, 20, 30, 40];
//     let part: &[i32] = &nums[1..3];        // [20, 30]
//
// The numbers are positions, and they start at 0. You may leave them out:
// `[..5]` starts at the beginning, `[6..]` goes to the end. A position after the
// end crashes the program.
//
// `&str` is the type of a piece of text, and `&[i32]` of a piece of a list of
// numbers. `.len()` gives the length of both.
//
// YOUR TASK: write the three functions. Return a part of what you are given.
//
// Check it:  cargo run -- check slices
// Stuck?     cargo run -- hint slices

/// The part before the first space, or the whole text if it has no space.
pub fn first_word(text: &str) -> &str {
    // TODO
    let end = space_position(text);
    todo!("the text up to position {end}")
}

/// The part after the first space, or "" if the text has no space.
pub fn after_first_word(text: &str) -> &str {
    // TODO
    let end = space_position(text);
    todo!("the text after position {end}")
}

/// The list without its first and its last number. If nothing is left, it is an
/// empty list. (Judges in sports do this with the points.)
pub fn without_ends(points: &[i32]) -> &[i32] {
    // TODO
    todo!("{points:?} without both ends")
}

/// The position of the first space. If there is none, it is the length of the
/// text. This one is ready to use.
fn space_position(text: &str) -> usize {
    text.find(' ').unwrap_or(text.len())
}
