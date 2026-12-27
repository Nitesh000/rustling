use modular_shop::catalog::Catalog;
use modular_shop::checkout::{Checkout, CheckoutError, Event, OrderId};
use modular_shop::inventory::{Inventory, OutOfStock};
use modular_shop::payments::{Declined, PaymentId, Payments};

#[test]
fn inventory_reserves_and_releases() {
    let mut inventory = Inventory::default();
    inventory.restock("tea", 5);
    inventory.restock("tea", 1);
    let reservation = inventory.reserve(&[("tea", 2)]).unwrap();
    assert_eq!((inventory.available("tea"), inventory.on_hand("tea")), (4, 6), "reserved goods are still in the warehouse");
    inventory.release(reservation);
    assert_eq!((inventory.available("tea"), inventory.on_hand("tea")), (6, 6));
    let reservation = inventory.reserve(&[("tea", 6)]).unwrap();
    inventory.commit(reservation);
    assert_eq!((inventory.available("tea"), inventory.on_hand("tea")), (0, 0));
    assert_eq!((inventory.available("pan"), inventory.on_hand("pan")), (0, 0));
}

#[test]
fn inventory_reserves_everything_or_nothing() {
    let mut inventory = Inventory::default();
    inventory.restock("tea", 5);
    inventory.restock("cup", 1);
    let failed = inventory.reserve(&[("tea", 2), ("cup", 2), ("pan", 1)]);
    assert_eq!(failed.unwrap_err(), OutOfStock { sku: "cup".into() });
    assert_eq!(inventory.available("tea"), 5, "the tea must be free again");
}

#[test]
fn inventory_adds_up_repeated_items() {
    let mut inventory = Inventory::default();
    inventory.restock("tea", 5);
    assert!(inventory.reserve(&[("tea", 3), ("tea", 3)]).is_err(), "3 + 3 is more than 5");
    assert_eq!(inventory.available("tea"), 5);
    let reservation = inventory.reserve(&[("tea", 3), ("tea", 2)]).unwrap();
    inventory.commit(reservation);
    assert_eq!(inventory.on_hand("tea"), 0);
}

/// Every customer except "broke" can pay.
#[derive(Default)]
struct FakePayments {
    charged: Vec<(String, u64)>,
    refunded: Vec<PaymentId>,
}

impl Payments for FakePayments {
    fn charge(&mut self, customer: &str, cents: u64) -> Result<PaymentId, Declined> {
        if customer == "broke" {
            return Err(Declined);
        }
        self.charged.push((customer.to_string(), cents));
        Ok(PaymentId(100 + self.charged.len() as u32))
    }

    fn refund(&mut self, payment: PaymentId) {
        self.refunded.push(payment);
    }
}

fn shop() -> Checkout<FakePayments> {
    let mut catalog = Catalog::default();
    catalog.set_price("tea", 300);
    catalog.set_price("cup", 500);
    let mut inventory = Inventory::default();
    inventory.restock("tea", 5);
    inventory.restock("cup", 1);
    Checkout::new(catalog, inventory, FakePayments::default())
}

#[test]
fn an_order_moves_goods_and_money() {
    let mut shop = shop();
    assert_eq!(shop.place_order("ada", &[("tea", 2), ("cup", 1)]), Ok(OrderId(1)));
    assert_eq!(shop.payments.charged, [("ada".to_string(), 1100)]);
    assert_eq!((shop.inventory.on_hand("tea"), shop.inventory.available("tea")), (3, 3));
    assert_eq!(shop.take_events(), [Event::OrderPlaced { order: OrderId(1), customer: "ada".into(), cents: 1100 }]);
    assert!(shop.take_events().is_empty(), "every event is taken once");
}

#[test]
fn a_failed_order_leaves_no_trace() {
    let mut shop = shop();
    assert_eq!(shop.place_order("ada", &[]), Err(CheckoutError::EmptyCart));
    assert_eq!(shop.place_order("ada", &[("tea", 99), ("pan", 1)]), Err(CheckoutError::UnknownProduct("pan".into())), "unknown products are checked before the stock");
    assert_eq!(shop.place_order("ada", &[("tea", 1), ("cup", 2)]), Err(CheckoutError::OutOfStock("cup".into())));
    assert!(shop.payments.charged.is_empty(), "no money without goods");
    assert_eq!(shop.place_order("broke", &[("tea", 5)]), Err(CheckoutError::PaymentDeclined));
    assert_eq!((shop.inventory.available("tea"), shop.inventory.on_hand("tea")), (5, 5), "the payment failed, so the goods must be free again");
    assert!(shop.take_events().is_empty());
    assert_eq!(shop.place_order("ada", &[("tea", 5)]), Ok(OrderId(1)), "failed orders use up no id");
}

#[test]
fn a_cancelled_order_is_undone_once() {
    let mut shop = shop();
    let first = shop.place_order("ada", &[("tea", 2), ("cup", 1)]).unwrap();
    let second = shop.place_order("bob", &[("tea", 1)]).unwrap();
    shop.take_events();
    // A later price must not matter for the refund.
    shop.catalog.set_price("tea", 1);

    assert!(shop.cancel(first));
    assert!(!shop.cancel(first), "nobody gets the money back twice");
    assert!(!shop.cancel(OrderId(77)));
    assert_eq!(shop.payments.refunded, [PaymentId(101)]);
    assert_eq!((shop.inventory.available("tea"), shop.inventory.available("cup")), (4, 1));
    assert_eq!(shop.take_events(), [Event::OrderCancelled { order: first }]);

    let third = shop.place_order("eve", &[("cup", 1)]).unwrap();
    assert!(third != first && third != second, "an id must never be used again");
}
