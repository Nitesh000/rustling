use schema_evolution::Problem::*;
use schema_evolution::{Breaking, Problem, breaking_changes};

/// Compares two versions of `message Order` and returns (number, problem).
#[track_caller]
fn order(old: &str, new: &str) -> Vec<(Option<i32>, Problem)> {
    let file = |body: &str| format!("syntax = \"proto3\"; message Order {{ {body} }}");
    let found = breaking_changes(&file(old), &file(new)).unwrap_or_else(|e| panic!("{e}"));
    assert!(found.iter().all(|b| b.message == "Order"), "{found:?}");
    found.into_iter().map(|b| (b.number, b.problem)).collect()
}

const FINE: Vec<(Option<i32>, Problem)> = vec![];

#[test]
fn growing_is_fine() {
    assert_eq!(order("string id = 1;", "string id = 1;"), FINE, "no change");
    assert_eq!(order("string id = 1;", "string id = 1; int32 count = 2;"), FINE, "a new field");
    assert_eq!(order("string id = 1;", "string order_id = 1;"), FINE, "names are not in the bytes");
    assert_eq!(
        order("string id = 1;", "optional string id = 1;"),
        FINE,
        "optional has the same bytes"
    );
}

#[test]
fn removed_numbers_must_be_reserved() {
    let old = "string id = 1; string note = 6;";
    assert_eq!(order(old, "string id = 1;"), [(Some(6), RemovedWithoutReserving)]);
    assert_eq!(
        order(old, "string id = 1; string note = 7;"),
        [(Some(6), RemovedWithoutReserving)],
        "a moved field"
    );
    assert_eq!(order(old, "string id = 1; reserved 6;"), FINE);
    assert_eq!(order(old, "string id = 1; reserved 5 to 7;"), FINE, "inside a range");
    assert_eq!(order(old, "string id = 1; reserved 2 to 6;"), FINE, "the last number of a range");
    assert_eq!(
        order(old, "string id = 1; reserved 2 to 5;"),
        [(Some(6), RemovedWithoutReserving)],
        "next to it"
    );
    assert_eq!(
        order(old, "string id = 1; reserved \"note\";"),
        [(Some(6), RemovedWithoutReserving)],
        "only the name"
    );
}

#[test]
fn reserved_numbers_stay_dead() {
    let old = "string id = 1; reserved 3, 5 to 7;";
    assert_eq!(order(old, "string id = 1; string note = 3;"), [(Some(3), ReservedNumberUsed)]);
    assert_eq!(order(old, "string id = 1; string note = 7;"), [(Some(7), ReservedNumberUsed)]);
    assert_eq!(order(old, "string id = 1; string note = 8;"), FINE);
}

#[test]
fn types_must_keep_their_bytes() {
    let changed = [(Some(1), TypeChanged)];
    assert_eq!(order("int32 n = 1;", "string n = 1;"), changed);
    assert_eq!(
        order("int32 n = 1;", "sint32 n = 1;"),
        changed,
        "both are i32 in Rust, but the bytes differ"
    );
    assert_eq!(order("fixed32 n = 1;", "float n = 1;"), changed);
    assert_eq!(order("Money n = 1;", "Price n = 1;"), changed, "another message");
    assert_eq!(
        order("double n = 1;", "Price n = 1;"),
        changed,
        "`field.r#type()` says double for a missing type"
    );
    assert_eq!(order("int32 n = 1;", "int64 n = 1;"), FINE);
    assert_eq!(order("uint64 n = 1;", "bool n = 1;"), FINE);
    assert_eq!(order("Money n = 1;", "Money amount = 1;"), FINE);
}

#[test]
fn one_or_many_is_a_difference() {
    assert_eq!(order("string tag = 1;", "repeated string tag = 1;"), [(Some(1), RepeatedChanged)]);
    assert_eq!(order("repeated string tag = 1;", "string tag = 1;"), [(Some(1), RepeatedChanged)]);
    assert_eq!(
        order("string tag = 1;", "repeated bytes tag = 1;"),
        [(Some(1), TypeChanged)],
        "one report per number"
    );
}

#[test]
fn a_whole_file() {
    let old = r#"
        syntax = "proto3";
        message Shop { string name = 1; int32 size = 2; string city = 3; }
        message Order { string id = 1; reserved 2; }
        message Coupon { string code = 1; }
    "#;
    let new = r#"
        syntax = "proto3";
        message Order { string id = 1; bool paid = 2; }
        message Shop { bytes name = 1; string town = 3; }
        message Refund { string id = 1; }
    "#;
    let b = |message: &str, number, problem| Breaking { message: message.into(), number, problem };
    assert_eq!(
        breaking_changes(old, new).unwrap(),
        [
            b("Coupon", None, MessageRemoved),
            b("Order", Some(2), ReservedNumberUsed),
            b("Shop", Some(1), TypeChanged),
            b("Shop", Some(2), RemovedWithoutReserving),
        ],
        "sorted by message and number"
    );
}

#[test]
fn a_broken_file_is_an_error() {
    assert!(breaking_changes("syntax = \"proto3\"; message {", "").is_err());
}
