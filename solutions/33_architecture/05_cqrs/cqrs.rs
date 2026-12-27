// cqrs: A second model for reading (one possible solution)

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
    /// What this order added to the revenue. Exactly this goes away again when it
    /// is cancelled, whatever has happened to the price since then.
    cents: u64,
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
        if position <= self.position {
            // We know this one already. Not an error: the queue does its job, and
            // an error would only make it send the event once more.
            return Ok(());
        }
        match event {
            Event::PriceChanged { product, cents } => {
                self.prices.insert(product.clone(), *cents);
            }
            Event::Ordered { order, product, count } => {
                let cents = self.price(product) * count;
                *self.revenue.entry(product.clone()).or_default() += cents;
                self.orders.insert(*order, OpenOrder { product: product.clone(), cents });
            }
            Event::Cancelled { order } => {
                if let Some(order) = self.orders.remove(order) {
                    // A plain `-=`. The `saturating_sub` that was here only hid
                    // that the numbers didn't fit together.
                    *self.revenue.entry(order.product).or_default() -= order.cents;
                }
            }
        }
        // In a database, the position and the table change in one transaction.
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
