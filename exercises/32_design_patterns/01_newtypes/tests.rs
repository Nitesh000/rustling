use newtypes::{Cents, CustomerId, Order, OrderId, Shop};
use std::any::TypeId;

#[test]
fn the_types_are_different() {
    let types = [TypeId::of::<CustomerId>(), TypeId::of::<OrderId>(), TypeId::of::<Cents>(), TypeId::of::<u64>()];
    for (i, a) in types.iter().enumerate() {
        for b in &types[i + 1..] {
            assert_ne!(a, b, "two of CustomerId, OrderId, Cents and u64 are still the same type, so the compiler can't tell them apart");
        }
    }
}

fn customer(id: u64) -> CustomerId {
    CustomerId::from(id)
}

fn order(id: u64) -> OrderId {
    OrderId::from(id)
}

fn cents(amount: u64) -> Cents {
    Cents::from(amount)
}

fn shop() -> Shop {
    let mut shop = Shop::default();
    // Customer 7 has order 1. Customer 1 has order 7.
    shop.add_order(order(1), Order { customer: customer(7), total: cents(1205) });
    shop.add_order(order(7), Order { customer: customer(1), total: cents(99) });
    shop
}

#[test]
fn the_right_customer_gets_the_money() {
    let mut shop = shop();
    shop.cancel(order(1)).unwrap();
    assert_eq!(shop.credit(customer(7)), cents(1205), "customer 7 cancelled an order of 12.05");
    assert_eq!(shop.credit(customer(1)), cents(0), "customer 1 has cancelled nothing");
    assert!(shop.cancel(order(1)).is_err(), "an order can't be cancelled twice");
}

#[test]
fn credit_adds_up() {
    let mut shop = shop();
    shop.add_order(order(8), Order { customer: customer(7), total: cents(100) });
    shop.cancel(order(1)).unwrap();
    shop.cancel(order(8)).unwrap();
    assert_eq!(shop.credit(customer(7)), cents(1305));
    assert_eq!(shop.credit_text(customer(7)), "Your credit: 13.05 EUR", "Cents should show itself as euros");
    assert_eq!(shop.credit_text(customer(5)), "Your credit: 0.00 EUR");
}
