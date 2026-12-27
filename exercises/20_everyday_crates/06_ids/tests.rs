use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use ids::{created_at_millis, import_id, new_order_id, new_share_id};
use uuid::Uuid;

#[test]
fn order_ids_sort_by_time() {
    let ids: Vec<Uuid> = (0..1000).map(|_| new_order_id()).collect();
    assert!(ids.is_sorted_by(|a, b| a < b), "every new id must be bigger than the one before");
}

#[test]
fn order_ids_know_their_time() {
    let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let before = now();
    let millis = created_at_millis(new_order_id()).expect("an order id contains the time");
    // Ids that are made very quickly may borrow a little from the future.
    assert!((before..=now() + 1000).contains(&millis), "{millis} isn't now, in milliseconds");
}

#[test]
fn reads_the_time_of_a_known_id() {
    let id: Uuid = "017f22e2-79b0-7cc3-98c4-dc0c0c07398f".parse().unwrap(); // from RFC 9562
    assert_eq!(created_at_millis(id), Some(1_645_557_742_000));
}

#[test]
fn share_ids_tell_nothing() {
    let id = new_share_id();
    assert_eq!(id.get_version_num(), 4, "{id} isn't purely random");
    assert_eq!(created_at_millis(id), None);
    let many: HashSet<Uuid> = (0..1000).map(|_| new_share_id()).collect();
    assert_eq!(many.len(), 1000);
}

#[test]
fn an_import_can_run_twice() {
    assert_eq!(import_id("shop", "42"), import_id("shop", "42"), "the same customer gets the same id");
    assert_eq!(import_id("shop", "42").get_version_num(), 5);
}

#[test]
fn different_customers_get_different_ids() {
    assert_ne!(import_id("shop", "42"), import_id("shop", "43"));
    assert_ne!(import_id("shop", "42"), import_id("crm", "42"), "the same number in two systems");
    assert_ne!(
        import_id("shop1", "23"),
        import_id("shop", "123"),
        "just joining both texts gives \"shop123\" for both"
    );
    assert_ne!(import_id("a:b", "c"), import_id("a", "b:c"), "a separator can be part of a name, too");
    assert_ne!(import_id("a/b", "c"), import_id("a", "b/c"), "a separator can be part of a name, too");
}
