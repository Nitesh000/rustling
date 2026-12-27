// newtypes: A number is not just a number (one possible solution)

use std::collections::HashMap;
use std::fmt;
use std::ops::Add;

// The fields are private. Outside of this file nobody can do arithmetic with an
// id by accident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CustomerId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(u64);

// No `Hash` here: nobody looks something up by its price. But amounts can be
// compared and added. Multiplying two of them makes no sense, so there is no `*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cents(u64);

impl From<u64> for CustomerId {
    fn from(id: u64) -> Self {
        CustomerId(id)
    }
}

impl From<u64> for OrderId {
    fn from(id: u64) -> Self {
        OrderId(id)
    }
}

impl From<u64> for Cents {
    fn from(cents: u64) -> Self {
        Cents(cents)
    }
}

impl Add for Cents {
    type Output = Cents;

    fn add(self, other: Cents) -> Cents {
        Cents(self.0 + other.0)
    }
}

impl fmt::Display for Cents {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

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
        // The two were swapped. Now that would be a compile error.
        self.add_credit(customer, id);
        self.orders.remove(&id);
        Ok(())
    }

    /// The text for the email to a customer.
    pub fn credit_text(&self, customer: CustomerId) -> String {
        format!("Your credit: {} EUR", self.credit(customer))
    }
}
