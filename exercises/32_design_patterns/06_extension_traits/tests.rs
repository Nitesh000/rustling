use extension_traits::{IteratorExt, ResultExt, StrExt};
use std::collections::HashMap;

#[test]
fn shorten_long_texts() {
    assert_eq!("Hello".shorten(4), "Hel…");
    assert_eq!("Hello".shorten(1), "…");
    assert_eq!("Hello".shorten(0), "", "at most 0 characters");
    assert_eq!(String::from("Hello").shorten(4), "Hel…", "a String can use the methods of str");
}

#[test]
fn shorten_leaves_short_texts_alone() {
    assert_eq!("Hello".shorten(5), "Hello");
    assert_eq!("".shorten(0), "");
}

#[test]
fn shorten_counts_characters_not_bytes() {
    assert_eq!("éééé".shorten(4), "éééé", "4 characters, although they need 8 bytes");
    assert_eq!("éééé".shorten(3), "éé…");
}

#[test]
fn count_by_works_for_every_iterator() {
    let words = ["tea", "cup", "plate"];
    assert_eq!(words.iter().count_by(|w| w.len()), HashMap::from([(3, 2), (5, 1)]));
    assert_eq!((1..=10).filter(|n| n % 3 == 0).count_by(|n| n % 2 == 0), HashMap::from([(true, 1), (false, 2)]));
    assert!(std::iter::empty::<u8>().count_by(|&n| n).is_empty());
}

#[test]
fn results_go_to_the_log() {
    let mut log = Vec::new();
    assert_eq!("42".parse::<u8>().ok_or_log(&mut log, "read age"), Some(42));
    assert!(log.is_empty(), "a success isn't logged");
    assert_eq!("x".parse::<u8>().ok_or_log(&mut log, "read age"), None);
    assert_eq!(Err::<(), _>("not found").ok_or_log(&mut log, "load user"), None);
    assert_eq!(log, ["read age: invalid digit found in string", "load user: not found"]);
}
