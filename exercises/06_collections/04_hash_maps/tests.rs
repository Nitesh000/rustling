use std::collections::HashMap;

use hash_maps::{price_list, set_price, total};

fn prices() -> HashMap<String, u32> {
    HashMap::from([("tea".to_string(), 250), ("cake".to_string(), 400), ("milk".to_string(), 50)])
}

#[test]
fn adds_up() {
    assert_eq!(total(&prices(), &["tea", "cake"]), Some(650));
    assert_eq!(total(&prices(), &["tea", "tea"]), Some(500), "two teas cost twice as much");
    assert_eq!(total(&prices(), &[]), Some(0), "buying nothing costs 0");
}

#[test]
fn an_unknown_item_has_no_total() {
    assert_eq!(total(&prices(), &["tea", "coffee"]), None, "coffee has no price");
}

#[test]
fn a_new_price() {
    let mut p = prices();
    assert_eq!(set_price(&mut p, "coffee", 300), None);
    assert_eq!(p.get("coffee"), Some(&300));
    assert_eq!(p.len(), 4);
}

#[test]
fn a_changed_price() {
    let mut p = prices();
    assert_eq!(set_price(&mut p, "tea", 270), Some(20));
    assert_eq!(set_price(&mut p, "tea", 200), Some(-70), "270 to 200");
    assert_eq!(p.get("tea"), Some(&200));
    assert_eq!(p.len(), 3, "changing a price doesn't add a product");
}

#[test]
fn the_list_is_sorted() {
    assert_eq!(price_list(&prices()), ["cake: 400", "milk: 50", "tea: 250"]);
    assert!(price_list(&HashMap::new()).is_empty());
}

#[test]
fn the_list_is_sorted_by_name_only() {
    let p = HashMap::from([("tea".to_string(), 250), ("tea bag".to_string(), 20)]);
    assert_eq!(
        price_list(&p),
        ["tea: 250", "tea bag: 20"],
        "\"tea\" comes before \"tea bag\". Did you sort the finished lines instead of the names?"
    );
}
