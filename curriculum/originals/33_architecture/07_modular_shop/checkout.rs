// The part that coordinates the other modules. It knows only their public
// functions.

use crate::catalog::Catalog;
use crate::inventory::Inventory;
use crate::payments::Payments;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(pub u32);

/// What other parts of the company want to know (mail, statistics ...). They
/// read it from `take_events`, so this module doesn't have to know them.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    OrderPlaced { order: OrderId, customer: String, cents: u64 },
    OrderCancelled { order: OrderId },
}

#[derive(Debug, PartialEq)]
pub enum CheckoutError {
    EmptyCart,
    UnknownProduct(String),
    OutOfStock(String),
    PaymentDeclined,
}

pub struct Checkout<P> {
    pub catalog: Catalog,
    pub inventory: Inventory,
    pub payments: P,
    // TODO: the orders, and the events that nobody has taken yet. What does
    // `cancel` have to know about an order?
}

impl<P: Payments> Checkout<P> {
    pub fn new(catalog: Catalog, inventory: Inventory, payments: P) -> Self {
        Checkout { catalog, inventory, payments }
    }

    /// Sells the items (sku and count). The ids of orders are 1, 2, 3 ..., and
    /// a failed order uses up no id. Whatever goes wrong: no money without
    /// goods, no goods without money, and nothing stays reserved.
    pub fn place_order(&mut self, customer: &str, items: &[(&str, u32)]) -> Result<OrderId, CheckoutError> {
        // TODO: check the errors in the order of `CheckoutError`.
        todo!("sell {items:?} to {customer}")
    }

    /// Takes an order back: the money returns to the customer, and the goods to
    /// the stock. `false` for an unknown order, or if it is cancelled already.
    pub fn cancel(&mut self, order: OrderId) -> bool {
        // TODO
        todo!("cancel {order:?}")
    }

    /// The events since the last call.
    pub fn take_events(&mut self) -> Vec<Event> {
        // TODO
        todo!()
    }
}
