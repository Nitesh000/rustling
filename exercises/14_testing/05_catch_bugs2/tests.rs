// catch_bugs2: Read the promise, test the promise
//
// Good tests come from the description of a function and not from its code. Go
// through the description sentence by sentence, and ask for each one: which
// input would show that the sentence is not true?
//
// Then think about what nobody wrote down: empty text, zero, the same thing
// twice, the wrong order, a missing part, a very large number.
//
// YOUR TASK: `parse_span` in catch_bugs2.rs is correct. There are eight broken
// versions of it, and most of them get the usual input right. Write tests that
// catch them all.
//
// Check it:  cargo run -- check catch_bugs2
// Stuck?     cargo run -- hint catch_bugs2

use catch_bugs2::parse_span;

#[test]
fn reads_minutes() {
    assert_eq!(parse_span("5m"), Some(300));
}

// TODO: more tests
