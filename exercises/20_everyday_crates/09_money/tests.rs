// money: Every cent counts
//
// Computers store an `f64` in binary, and 0.1 has no exact binary form. So
// `0.1 + 0.2 == 0.3` is false, and sums of money drift. The crate
// `rust_decimal` calculates like people do on paper:
//
//     dec!(0.1) + dec!(0.2) == dec!(0.3)     // true
//
// What stays difficult is rounding. How do you round exactly half a cent? What
// happens to the last cent if three people share 10.00? Such rules must be
// written down, and tested.
//
// YOUR TASK: money.rs is correct. Read it. We also have versions of it with a
// bug in each. Write tests that pass on the correct code and fail on every bug.
//
// Check it:  cargo run -- check money
// Stuck?     cargo run -- hint money

use money::{invoice_total, split, vat};
use rust_decimal::dec;

#[test]
fn tax_of_a_round_number() {
    assert_eq!(vat(dec!(100), dec!(20)), dec!(20));
}

#[test]
fn an_invoice_with_one_line() {
    assert_eq!(invoice_total(&[(dec!(10), 1)], dec!(20)), dec!(12));
}

#[test]
fn an_even_split() {
    assert_eq!(split(dec!(9.00), 3), [dec!(3), dec!(3), dec!(3)]);
}

// TODO: more tests
