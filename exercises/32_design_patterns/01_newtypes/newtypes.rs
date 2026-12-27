// newtypes: A number is not just a number
//
// Both ids are `u64`, so the compiler is happy when somebody mixes them up. A
// type alias (`type`) doesn't help, because it is only a second name for the
// same type. A struct with one field is a new type, and costs nothing at run
// time:
//
//     #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
//     pub struct TableId(u64);
//
// YOUR TASK: one customer got the refund of somebody else. Turn the three
// aliases into real types and let the compiler show you the mistakes. The
// tests create the values with `from`: each type needs `From<u64>`. `Cents`
// also needs `+`, and shows itself as `12.05`.
//
// Check it:  cargo run -- check newtypes
// Stuck?     cargo run -- hint newtypes

use std::collections::HashMap;

pub type CustomerId = u64;
pub type OrderId = u64;
pub type Cents = u64;

pub struct Order {
    pub customer: CustomerId,
    pub total: Cents,
}

#[derive(Default)]
pub struct Shop {
    orders: HashMap<OrderId, Order>,
    credit: HashMap<CustomerId, Cents>,
}

impl Shop {
    pub fn add_order(&mut self, id: OrderId, order: Order) {
        self.orders.insert(id, order);
    }

    pub fn credit(&self, customer: CustomerId) -> Cents {
        self.credit.get(&customer).copied().unwrap_or(Cents::from(0_u64))
    }

    /// Gives a customer credit for an order.
    fn add_credit(&mut self, customer: CustomerId, order: OrderId) {
        if let Some(order) = self.orders.get(&order) {
            let old = self.credit(customer);
            self.credit.insert(customer, old + order.total);
        }
    }

    /// Cancels an order. The customer gets the money back as credit.
    pub fn cancel(&mut self, id: OrderId) -> Result<(), String> {
        let customer = self.orders.get(&id).ok_or("no such order")?.customer;
        self.add_credit(id, customer);
        self.orders.remove(&id);
        Ok(())
    }

    /// The text for the email to a customer.
    pub fn credit_text(&self, customer: CustomerId) -> String {
        format!("Your credit: {} EUR", self.credit(customer))
    }
}
