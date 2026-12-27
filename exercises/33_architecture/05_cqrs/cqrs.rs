// cqrs: A second model for reading
//
// Orders are written one by one, but the boss wants a table of the revenue per
// product, and at once. Calculating it from all orders takes too long. CQRS
// separates the two sides: the write side produces events, and a "read model"
// listens and always has the finished table.
//
// The events come through a message queue. Such queues promise "at least once":
// after a crash or a lost confirmation, the same events come again. Every event
// has a position (1, 2, 3 ...), always in the right order.
//
// YOUR TASK: the numbers in the table don't match the accounts. They are too
// high after every restart of the queue, and they change in a strange way when
// orders are cancelled. Find both bugs.
//
// The revenue of an order is count * price at the time of the order.
//
// Check it:  cargo run -- check cqrs
// Stuck?     cargo run -- hint cqrs

use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub enum Event {
    PriceChanged { product: String, cents: u64 },
    Ordered { order: u32, product: String, count: u64 },
    Cancelled { order: u32 },
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    /// An event is missing. The queue has to start again at this position.
    Gap { expected: u64 },
}

struct OpenOrder {
    product: String,
    count: u64,
}

/// The read model: revenue per product.
#[derive(Default)]
pub struct RevenueTable {
    /// The position of the last event that we have worked in.
    position: u64,
    prices: HashMap<String, u64>,
    orders: HashMap<u32, OpenOrder>,
    revenue: BTreeMap<String, u64>,
}

impl RevenueTable {
    pub fn handle(&mut self, position: u64, event: &Event) -> Result<(), Problem> {
        if position > self.position + 1 {
            return Err(Problem::Gap { expected: self.position + 1 });
        }
        match event {
            Event::PriceChanged { product, cents } => {
                self.prices.insert(product.clone(), *cents);
            }
            Event::Ordered { order, product, count } => {
                let cents = self.price(product) * count;
                *self.revenue.entry(product.clone()).or_default() += cents;
                self.orders.insert(*order, OpenOrder { product: product.clone(), count: *count });
            }
            Event::Cancelled { order } => {
                if let Some(order) = self.orders.remove(order) {
                    let cents = self.price(&order.product) * order.count;
                    let revenue = self.revenue.entry(order.product).or_default();
                    *revenue = revenue.saturating_sub(cents);
                }
            }
        }
        self.position = position;
        Ok(())
    }

    fn price(&self, product: &str) -> u64 {
        self.prices.get(product).copied().unwrap_or(0)
    }

    /// The query is only a lookup. That is the point of a read model.
    pub fn revenue(&self, product: &str) -> u64 {
        self.revenue.get(product).copied().unwrap_or(0)
    }

    /// The product with the highest revenue.
    pub fn best_seller(&self) -> Option<&str> {
        self.revenue.iter().max_by_key(|(_, cents)| **cents).map(|(product, _)| product.as_str())
    }
}
