// property_tests: Let the computer invent the examples
//
// You think of ten examples. The crate `proptest` tries 256 random ones, and
// when one fails, it looks for the smallest input that still fails. In return
// you describe what is true for EVERY input. Useful patterns:
//
//   - There and back: decode(encode(x)) == x
//   - Always true: the result is sorted, short enough, has no line breaks, ...
//   - Compare with a simple, slow version that is obviously right.
//
// A strategy says what the inputs look like:
//
//     any::<i32>()                    any number
//     vec(0..10, 1..5)                1 to 4 numbers from 0 to 9
//     "[a-c ]{0,8}"                   text with up to 8 of these characters
//
// Random text rarely contains the few characters that matter. Choose a small
// alphabet that is full of trouble.
//
// YOUR TASK: property_tests.rs is correct. Write properties for its three
// functions that catch every broken version.
//
// Check it:  cargo run -- check property_tests
// Stuck?     cargo run -- hint property_tests

use property_tests::{join_fields, merge_sorted, split_fields};
use proptest::collection::vec;
use proptest::prelude::*;

proptest! {
    // Don't write failing inputs to a file.
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn a_simple_field_survives(field in "[a-z]{1,8}") {
        let line = join_fields(std::slice::from_ref(&field));
        prop_assert_eq!(split_fields(&line), [field]);
    }

    // TODO: several fields, with harder characters

    #[test]
    fn merging_with_nothing_changes_nothing(mut list in vec(any::<i32>(), 0..3)) {
        list.sort();
        prop_assert_eq!(merge_sorted(&list, &[]), list);
    }

    // TODO: a stronger property for `merge_sorted`
}
