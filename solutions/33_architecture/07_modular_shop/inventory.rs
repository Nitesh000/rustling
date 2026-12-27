// modular_shop: A shop made of modules (one possible solution)

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub struct OutOfStock {
    pub sku: String,
}

/// Goods that are set aside for one customer. It can't be copied, and `commit`
/// and `release` take it away. So nobody can use the same reservation twice.
#[derive(Debug)]
#[must_use = "a reservation has to be committed or released"]
pub struct Reservation {
    items: Vec<(String, u32)>,
}

#[derive(Default)]
struct Stock {
    on_hand: u32,
    /// Always at most `on_hand`.
    reserved: u32,
}

#[derive(Default)]
pub struct Inventory {
    stock: HashMap<String, Stock>,
}

impl Inventory {
    /// New goods have arrived.
    pub fn restock(&mut self, sku: &str, count: u32) {
        self.stock.entry(sku.to_string()).or_default().on_hand += count;
    }

    /// How many pieces can still be reserved?
    pub fn available(&self, sku: &str) -> u32 {
        self.stock.get(sku).map_or(0, |stock| stock.on_hand - stock.reserved)
    }

    /// How many pieces are in the warehouse, including the reserved ones?
    pub fn on_hand(&self, sku: &str) -> u32 {
        self.stock.get(sku).map_or(0, |stock| stock.on_hand)
    }

    /// Sets everything aside, or nothing at all. The same sku may be in the list
    /// several times. The error names the first item that doesn't fit.
    pub fn reserve(&mut self, items: &[(&str, u32)]) -> Result<Reservation, OutOfStock> {
        // Reserving step by step handles repeated items correctly: the second one
        // sees what the first has left. If one fails, we give back the others.
        let mut reservation = Reservation { items: Vec::new() };
        for &(sku, count) in items {
            if self.available(sku) < count {
                self.release(reservation);
                return Err(OutOfStock { sku: sku.to_string() });
            }
            self.stock.entry(sku.to_string()).or_default().reserved += count;
            reservation.items.push((sku.to_string(), count));
        }
        Ok(reservation)
    }

    /// The goods leave the warehouse.
    pub fn commit(&mut self, reservation: Reservation) {
        for (sku, count) in reservation.items {
            let stock = self.stock.entry(sku).or_default();
            stock.reserved -= count;
            stock.on_hand -= count;
        }
    }

    /// The goods are free for others again.
    pub fn release(&mut self, reservation: Reservation) {
        for (sku, count) in reservation.items {
            self.stock.entry(sku).or_default().reserved -= count;
        }
    }
}
