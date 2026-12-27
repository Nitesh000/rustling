use vending_machine::{Coin, Outcome, Slot, VendingMachine};

fn slot(product: &str, price: u32, left: u32) -> Slot {
    Slot { product: product.to_string(), price, left }
}

/// Slot 0: water for 80 cents, slot 1: one chocolate for 120, slot 2: empty.
fn machine() -> VendingMachine {
    VendingMachine::new(vec![slot("water", 80, 5), slot("chocolate", 120, 1), slot("nuts", 150, 0)])
}

fn sold(product: &str, change: u32) -> Outcome {
    Outcome::Sold { product: product.to_string(), change }
}

#[test]
fn coins_add_up() {
    let mut m = machine();
    assert_eq!(m.insert(Coin::Ten), 10);
    assert_eq!(m.insert(Coin::Twenty), 30);
    assert_eq!(m.insert(Coin::Fifty), 80);
    assert_eq!(m.insert(Coin::Euro), 180);
}

#[test]
fn sells_with_change() {
    let mut m = machine();
    m.insert(Coin::Euro);
    assert_eq!(m.press(0), sold("water", 20));
}

#[test]
fn sells_for_the_exact_price() {
    let mut m = machine();
    m.insert(Coin::Euro);
    m.insert(Coin::Twenty);
    assert_eq!(m.press(1), sold("chocolate", 0));
}

#[test]
fn a_sale_uses_up_the_credit() {
    let mut m = machine();
    m.insert(Coin::Euro);
    m.insert(Coin::Euro);
    assert_eq!(m.press(0), sold("water", 120));
    assert_eq!(
        m.press(0),
        Outcome::PayMore { missing: 80 },
        "the change was paid out, so the next product has to be paid again"
    );
}

#[test]
fn too_little_money_keeps_the_credit() {
    let mut m = machine();
    m.insert(Coin::Fifty);
    assert_eq!(m.press(1), Outcome::PayMore { missing: 70 });
    m.insert(Coin::Fifty);
    m.insert(Coin::Twenty);
    assert_eq!(m.press(1), sold("chocolate", 0), "the first 50 cents must still count");
}

#[test]
fn the_last_one_can_be_sold_once() {
    let mut m = machine();
    m.insert(Coin::Euro);
    m.insert(Coin::Twenty);
    assert_eq!(m.press(1), sold("chocolate", 0));
    assert_eq!(m.press(1), Outcome::SoldOut, "there was only one chocolate");
}

#[test]
fn sold_out_wins_over_missing_money() {
    let mut m = machine();
    assert_eq!(m.press(2), Outcome::SoldOut, "nobody should insert coins for a product that is gone");
    m.insert(Coin::Euro);
    m.insert(Coin::Euro);
    assert_eq!(m.press(2), Outcome::SoldOut);
    assert_eq!(m.press(0), sold("water", 120), "the customer can still choose something else");
}

#[test]
fn a_failed_try_does_not_use_up_products() {
    let mut m = VendingMachine::new(vec![slot("water", 80, 1)]);
    assert_eq!(m.press(0), Outcome::PayMore { missing: 80 });
    m.insert(Coin::Euro);
    assert_eq!(m.press(0), sold("water", 20));
}

#[test]
fn wrong_button() {
    let mut m = machine();
    m.insert(Coin::Ten);
    assert_eq!(m.press(3), Outcome::NoSuchSlot);
    assert_eq!(m.cancel(), Some(10), "a wrong button must not cost money");
}

#[test]
fn cancel_pays_out_once() {
    let mut m = machine();
    assert_eq!(m.cancel(), None);
    m.insert(Coin::Fifty);
    m.insert(Coin::Ten);
    assert_eq!(m.cancel(), Some(60));
    assert_eq!(m.cancel(), None, "the money must not be paid out twice");
}
