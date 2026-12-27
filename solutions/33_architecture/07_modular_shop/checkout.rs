// The part that coordinates the other modules. It knows only their public
// functions.

use crate::catalog::Catalog;
use crate::inventory::Inventory;
use crate::payments::{Declined, PaymentId, Payments};
use std::collections::HashMap;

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

/// What we need to take an order back.
struct Order {
    items: Vec<(String, u32)>,
    payment: PaymentId,
}

pub struct Checkout<P> {
    pub catalog: Catalog,
    pub inventory: Inventory,
    pub payments: P,
    orders: HashMap<OrderId, Order>,
    // Not `orders.len()`: that gets smaller when an order is cancelled.
    last_id: u32,
    events: Vec<Event>,
}

impl<P: Payments> Checkout<P> {
    pub fn new(catalog: Catalog, inventory: Inventory, payments: P) -> Self {
        Checkout { catalog, inventory, payments, orders: HashMap::new(), last_id: 0, events: Vec::new() }
    }

    /// Sells the items (sku and count). The ids of orders are 1, 2, 3 ..., and
    /// a failed order uses up no id. Whatever goes wrong: no money without
    /// goods, no goods without money, and nothing stays reserved.
    pub fn place_order(&mut self, customer: &str, items: &[(&str, u32)]) -> Result<OrderId, CheckoutError> {
        if items.is_empty() {
            return Err(CheckoutError::EmptyCart);
        }
        let mut cents = 0;
        for &(sku, count) in items {
            let price = self.catalog.price(sku).ok_or_else(|| CheckoutError::UnknownProduct(sku.to_string()))?;
            cents += price * u64::from(count);
        }
        // From here on, everything that fails has to undo the steps before it.
        // The payment comes late, because it is the hardest to undo.
        let reservation = self.inventory.reserve(items).map_err(|e| CheckoutError::OutOfStock(e.sku))?;
        let payment = match self.payments.charge(customer, cents) {
            Ok(payment) => payment,
            Err(Declined) => {
                self.inventory.release(reservation);
                return Err(CheckoutError::PaymentDeclined);
            }
        };
        self.inventory.commit(reservation);

        self.last_id += 1;
        let id = OrderId(self.last_id);
        let items = items.iter().map(|&(sku, count)| (sku.to_string(), count)).collect();
        self.orders.insert(id, Order { items, payment });
        self.events.push(Event::OrderPlaced { order: id, customer: customer.to_string(), cents });
        Ok(id)
    }

    /// Takes an order back: the money returns to the customer, and the goods to
    /// the stock. `false` for an unknown order, or if it is cancelled already.
    pub fn cancel(&mut self, order: OrderId) -> bool {
        // `remove` makes sure that nobody gets their money back twice.
        let Some(Order { items, payment }) = self.orders.remove(&order) else {
            return false;
        };
        self.payments.refund(payment);
        for (sku, count) in items {
            self.inventory.restock(&sku, count);
        }
        self.events.push(Event::OrderCancelled { order });
        true
    }

    /// The events since the last call.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
}
