// What is for sale, and for how much. You don't need to edit this.

use std::collections::HashMap;

#[derive(Default)]
pub struct Catalog {
    prices: HashMap<String, u64>,
}

impl Catalog {
    pub fn set_price(&mut self, sku: &str, cents: u64) {
        self.prices.insert(sku.to_string(), cents);
    }

    pub fn price(&self, sku: &str) -> Option<u64> {
        self.prices.get(sku).copied()
    }
}
