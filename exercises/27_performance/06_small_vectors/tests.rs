mod counter;

use counter::count;
use small_vectors::{Parts, match_path, parts};

#[test]
fn splits_paths() {
    assert_eq!(parts("/users/7/").as_slice(), ["users", "7"]);
    assert_eq!(parts("a//b").as_slice(), ["a", "b"]);
    assert!(parts("/").is_empty());
}

#[test]
fn matches_patterns() {
    let values = match_path("/users/{id}/orders/{order}", "/users/7/orders/99").expect("the path fits the pattern");
    assert_eq!(values.as_slice(), ["7", "99"]);
    assert!(match_path("/health", "/health").expect("a fixed path fits itself").is_empty());
    assert!(match_path("/users/{id}", "/orders/7").is_none());
    assert!(match_path("/users/{id}", "/users").is_none());
    assert!(match_path("/users/{id}", "/users/7/orders").is_none());
}

#[test]
fn long_paths_still_work() {
    let path = "/a/b/c/d/e/f/g/h/i/j";
    assert_eq!(parts(path).len(), 10, "SmallVec moves to the heap when the list gets long");
    let values = match_path("/{1}/{2}/{3}/{4}/{5}/{6}/{7}/{8}/{9}/{10}", path).expect("the path fits the pattern");
    assert_eq!(values.as_slice(), ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]);
}

#[test]
fn normal_paths_need_no_allocation() {
    let (list, work) = count(|| parts("/1/2/3/4/5/6/7/8"));
    assert_eq!(list.len(), 8);
    assert_eq!(work.allocations, 0, "parts allocates for a path with 8 parts");

    let (values, work) = count(|| match_path("/a/{1}/b/{2}/c/{3}/d/{4}", "/a/1/b/2/c/3/d/4"));
    assert_eq!(values.map(|v| v.len()), Some(4));
    assert_eq!(work.allocations, 0, "match_path allocates. Which copies does it really need?");
}

#[test]
fn the_value_stays_small() {
    let size = size_of::<Parts>();
    assert!(size <= 160, "Parts is {size} bytes, and every move copies them all. Room for 8 parts is enough");
}
