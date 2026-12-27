// snapshots: Checking a whole page at once
//
// Some results are long: a report, an error message, generated code. Instead of
// twenty asserts you can compare the whole text with a stored copy, called a
// snapshot. With the crate `insta` the copy can live inside the test:
//
//     insta::assert_snapshot!(greeting("Ana"), @"Hello, Ana!");
//
// How people work with it: write `@""`, run the test, and look at the text in
// the failure message. If it is right, paste it in. For text with several lines
// use r"..." and put the text on lines of its own. (The tool `cargo insta
// review` does the pasting for you, but you don't need it here.)
//
// A snapshot only helps if you READ it before you accept it. And it has to be
// the same on every run: replace times and random ids before you compare.
//
// YOUR TASK: `receipt` in snapshots.rs is correct. Finish `scrub`, and write
// snapshot tests that catch every broken version. One receipt with well-chosen
// lines finds most of them.
//
// Check it:  cargo run -- check snapshots
// Stuck?     cargo run -- hint snapshots

use snapshots::{Line, receipt};

/// Replaces the time after "Printed: " with `[time]`.
fn scrub(text: &str) -> String {
    // TODO
    text.to_string()
}

#[test]
fn an_empty_receipt_has_a_title() {
    let text = scrub(&receipt(&[], 0));
    insta::assert_snapshot!(text.lines().next().unwrap(), @"====== CORNER  SHOP ======");
}

#[test]
fn a_receipt_names_the_product() {
    let text = scrub(&receipt(&[Line { name: "Bread", count: 1, cents: 320 }], 0));
    assert!(text.contains("Bread"));
}

// TODO: snapshots of whole receipts
