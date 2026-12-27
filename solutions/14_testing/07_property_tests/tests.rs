// property_tests: Let the computer invent the examples (one possible solution)

use property_tests::{join_fields, merge_sorted, split_fields};
use proptest::collection::vec;
use proptest::prelude::*;

/// Short fields made of the special characters, `n` (because of `\n`) and one
/// letter that takes more than one byte.
fn fields() -> impl Strategy<Value = Vec<String>> {
    vec(r"[,\\\nnä]{0,6}", 1..20)
}

/// From a small range, so that equal numbers are common.
fn sorted_list() -> impl Strategy<Value = Vec<i32>> {
    vec(-5..5, 0..20).prop_map(|mut list| {
        list.sort();
        list
    })
}

proptest! {
    // Don't write failing inputs to a file.
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn fields_survive_the_round_trip(fields in fields()) {
        prop_assert_eq!(split_fields(&join_fields(&fields)), fields);
    }

    // The round trip alone can't see this: without the escaping of new lines
    // both functions still agree with each other.
    #[test]
    fn the_result_is_one_line(fields in fields()) {
        prop_assert!(!join_fields(&fields).contains('\n'));
    }

    #[test]
    fn merging_is_the_same_as_sorting_everything(a in sorted_list(), b in sorted_list()) {
        let mut expected = [a.clone(), b.clone()].concat();
        expected.sort(); // slower, but obviously right
        prop_assert_eq!(merge_sorted(&a, &b), expected);
    }
}
