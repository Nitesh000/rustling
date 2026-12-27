use std::cmp::Ordering;
use trait_bounds::{Reading, count, largest};

/// Can be compared, and nothing else: no Clone, no Copy, no Debug, no Ord.
#[derive(PartialEq, PartialOrd)]
struct Score(f64);

/// Can be a key in a map, and nothing else.
#[derive(PartialEq, Eq, Hash)]
struct Tag(&'static str);

/// Has no traits at all.
struct Raw(u8);

#[test]
fn largest_finds_the_maximum() {
    assert_eq!(largest(&[3, 9, 2]), Some(&9));
    assert_eq!(largest(&["pear", "apple"]), Some(&"pear"));
    assert_eq!(largest::<i32>(&[]), None);
}

#[test]
fn largest_only_needs_a_comparison() {
    // If this line doesn't compile, `largest` asks for more than it uses.
    let best = largest(&[Score(1.5), Score(2.5)]).unwrap().0;
    assert_eq!(best.total_cmp(&2.5), Ordering::Equal);
}

#[test]
fn count_only_needs_what_a_key_needs() {
    let counts = count(vec![Tag("rust"), Tag("go"), Tag("rust")]);
    assert_eq!(counts.get(&Tag("rust")), Some(&2));
    assert_eq!(counts.get(&Tag("go")), Some(&1));
    assert_eq!(counts.len(), 2);
}

#[test]
fn report_compares_and_prints() {
    assert_eq!(Reading { value: 20, limit: 90 }.report(), "ok: 20");
    assert_eq!(Reading { value: 90, limit: 90 }.report(), "ok: 90");
    assert_eq!(Reading { value: 95.5, limit: 90.0 }.report(), "WARNING: 95.5 is over 90");
}

#[test]
fn into_value_works_for_every_type() {
    // If this line doesn't compile, `into_value` got a bound that it doesn't need.
    assert_eq!(Reading { value: Raw(7), limit: Raw(9) }.into_value().0, 7);
}
