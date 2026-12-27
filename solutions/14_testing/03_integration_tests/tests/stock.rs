// integration_tests: Tests from the outside (one possible solution)

mod common;

use common::Shop;

#[test]
fn a_new_shop_is_empty() {
    let shop = Shop::new();
    assert_eq!(shop.open().count("apple"), 0);
}

#[test]
fn added_items_are_there_after_a_restart() {
    let shop = Shop::new();
    let mut stock = shop.open();
    stock.add("apple", 5).unwrap();
    stock.add("pear", 1).unwrap();
    stock.add("apple", 2).unwrap();
    assert_eq!(stock.count("apple"), 7);

    // Asking `stock` again would only test the memory. A second `open` reads
    // what really arrived in the file.
    let reopened = shop.open();
    assert_eq!(reopened.count("apple"), 7);
    assert_eq!(reopened.count("pear"), 1);
}

#[test]
fn taken_items_are_gone_after_a_restart() {
    let shop = Shop::new();
    let mut stock = shop.open();
    stock.add("apple", 5).unwrap();
    assert!(stock.take("apple", 5).unwrap(), "taking the very last one is fine");
    assert_eq!(shop.open().count("apple"), 0);
}

#[test]
fn a_refused_take_changes_nothing() {
    let shop = Shop::new();
    let mut stock = shop.open();
    stock.add("apple", 2).unwrap();
    assert!(!stock.take("apple", 3).unwrap());
    assert_eq!(stock.count("apple"), 2);
}

#[test]
fn names_may_contain_an_equals_sign() {
    let shop = Shop::new();
    shop.open().add("mug E=mc2", 3).unwrap();
    assert_eq!(shop.open().count("mug E=mc2"), 3);
}
