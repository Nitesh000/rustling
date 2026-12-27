use std::cell::Cell;
use std::collections::HashMap;

use entry_api::{by_city, cached_page, count_votes};

#[test]
fn every_vote_counts() {
    let counts = count_votes(&["Ada", "Bo", "Ada", "Ada"]);
    assert_eq!(counts, HashMap::from([("Ada".to_string(), 3), ("Bo".to_string(), 1)]));
}

#[test]
fn no_votes() {
    assert!(count_votes(&[]).is_empty());
}

#[test]
fn nobody_gets_lost() {
    let groups = by_city(&[("Ada", "Lagos"), ("Bo", "Oslo"), ("Chen", "Lagos"), ("Ada", "Lagos")]);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups["Lagos"], ["Ada", "Chen", "Ada"], "everybody from Lagos, in the order of the list");
    assert_eq!(groups["Oslo"], ["Bo"]);
}

#[test]
fn a_page_is_loaded_once() {
    let calls = Cell::new(0);
    let load = |page: u32| {
        calls.set(calls.get() + 1);
        format!("text of page {page}")
    };
    let mut cache = HashMap::new();
    assert_eq!(cached_page(&mut cache, 7, load), "text of page 7");
    assert_eq!(cached_page(&mut cache, 7, load), "text of page 7");
    assert_eq!(calls.get(), 1, "page 7 was in the cache the second time, so `load` must not run again");
    assert_eq!(cached_page(&mut cache, 8, load), "text of page 8");
    assert_eq!(calls.get(), 2, "page 8 is a different page");
}
