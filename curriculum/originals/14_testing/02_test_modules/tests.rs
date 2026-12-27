// test_modules: Tests next to the code
//
// Unit tests live in the same crate as the code, usually in a module called
// `tests` with `#[cfg(test)]` above it, so they are never part of the finished
// program. A child module may use the private items of its parent. So unit
// tests can call functions that users of the crate can't even see.
//
// Three more tools:
//
//     #[test]
//     #[should_panic(expected = "part of the message")]
//     fn it_panics() { ... }
//
//     #[test]
//     fn with_question_mark() -> Result<(), String> { ...?; Ok(()) }
//
//     assert!(condition, "why this matters, value was {x}");
//
// YOUR TASK: test_modules.rs is correct. Write tests that find the bug in each
// of our broken versions. Test the private function `position` too, and what
// happens with input that is wrong.
//
// Check it:  cargo run -- check test_modules
// Stuck?     cargo run -- hint test_modules

use super::*;

#[test]
fn reads_a_seat() -> Result<(), String> {
    assert_eq!(parse_seat("C12")?, Seat { row: 'C', number: 12 });
    Ok(())
}

// TODO: more tests
