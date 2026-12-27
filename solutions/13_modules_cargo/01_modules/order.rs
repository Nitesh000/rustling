// The parent declares its children: this loads order/discount.rs. Declaring it
// in modules.rs would look for a discount.rs next to modules.rs.
pub mod discount;

use crate::menu::Dish;

/// What one table ordered.
#[derive(Default)]
pub struct Order {
    pub dishes: Vec<Dish>,
}

impl Order {
    /// The price before any discount.
    pub fn subtotal(&self) -> u32 {
        self.dishes.iter().map(|dish| dish.cents).sum()
    }

    /// The price that the guests pay.
    pub fn total(&self) -> u32 {
        self.subtotal() - discount::for_order(self)
    }
}
