// table_tests: One test, many cases
//
// Ten copies of a test that differ in one number are hard to read and to
// change. A loop is shorter, but it stops at the first failure. The crate
// `rstest` turns a table into tests with a name each:
//
//     #[rstest]
//     #[case::free_for_babies(0, 0)]
//     #[case::adults(30, 1200)]
//     fn price(#[case] age: u32, #[case] expected: u32) {
//         assert_eq!(ticket_price(age), expected);
//     }
//
// `#[values(...)]` on a parameter runs the test for each value, and with two
// such parameters for every combination.
//
// YOUR TASK: `shipping` in table_tests.rs is correct. Fill the table below and
// add a test with `#[values]`, until every broken version is caught. Look at
// both sides of every border.
//
// Check it:  cargo run -- check table_tests
// Stuck?     cargo run -- hint table_tests

use rstest::rstest;
use table_tests::Zone::{self, *};
use table_tests::shipping;

#[rstest]
#[case::small_at_home(300, Home, 390)]
// TODO: more cases
fn normal_shipping(#[case] grams: u32, #[case] zone: Zone, #[case] expected: u32) {
    assert_eq!(shipping(grams, zone, false), Some(expected));
}

// TODO: express, and the parcels that we don't ship
#[rstest]
fn no_parcel_without_weight(#[values(Home, Europe)] zone: Zone) {
    assert_eq!(shipping(0, zone, false), None);
}
