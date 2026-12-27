// modular_shop: A shop made of modules
//
// Many companies start with one program, and after five years everything uses
// everything. A "modular monolith" avoids that without the trouble of many
// small services. Each module owns its data, and others go through its public
// functions. Later a module can move out, because its border exists already.
//
//     checkout  ->  catalog      what does it cost?
//               ->  inventory    set the goods aside
//               ->  payments     take the money (a trait)
//
// An order touches three modules, and step three can fail. Then step two has to
// be undone. That is why goods are first RESERVED, and only leave the stock when
// the payment has worked.
//
// YOUR TASK: write the module `inventory` (here) and then `checkout.rs`. The
// other files show what you can use.
//
// Check it:  cargo run -- check modular_shop
// Stuck?     cargo run -- hint modular_shop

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
pub struct Inventory {
    // TODO
}

impl Inventory {
    /// New goods have arrived.
    pub fn restock(&mut self, sku: &str, count: u32) {
        // TODO
        todo!("add {count} of {sku}")
    }

    /// How many pieces can still be reserved?
    pub fn available(&self, sku: &str) -> u32 {
        // TODO
        todo!("count {sku}")
    }

    /// How many pieces are in the warehouse, including the reserved ones?
    pub fn on_hand(&self, sku: &str) -> u32 {
        // TODO
        todo!("count {sku}")
    }

    /// Sets everything aside, or nothing at all. The same sku may be in the list
    /// several times. The error names the first item that doesn't fit.
    pub fn reserve(&mut self, items: &[(&str, u32)]) -> Result<Reservation, OutOfStock> {
        // TODO
        todo!("reserve {items:?}")
    }

    /// The goods leave the warehouse.
    pub fn commit(&mut self, reservation: Reservation) {
        // TODO
        todo!("ship {:?}", reservation.items)
    }

    /// The goods are free for others again.
    pub fn release(&mut self, reservation: Reservation) {
        // TODO
        todo!("free {:?}", reservation.items)
    }
}
