// catch_bugs1: Your first bug hunt
//
// A test is a function with `#[test]` above it. It fails when it panics, and
// `assert_eq!(left, right)` panics when the two sides differ.
//
// YOUR TASK: catch_bugs1.rs is correct. We also have versions of it with a bug
// in each. Write tests that pass on the correct code and fail on every bug.
//
// Check it:  cargo run -- check catch_bugs1
// Stuck?     cargo run -- hint catch_bugs1

use catch_bugs1::ticket_price;

#[test]
fn adults_pay_the_full_price() {
    assert_eq!(ticket_price(30), 1200);
}

// TODO: more tests
