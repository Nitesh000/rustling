// This file is finished.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dish {
    pub name: &'static str,
    pub cents: u32,
}

pub const SOUP: Dish = Dish { name: "Soup", cents: 650 };
pub const PIZZA: Dish = Dish { name: "Pizza", cents: 1200 };
pub const COFFEE: Dish = Dish { name: "Coffee", cents: 300 };
