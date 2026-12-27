// hash_maps: Prices by name
//
// A `HashMap<K, V>` finds a value by its key, however many there are:
//
//     let mut ages = HashMap::new();
//     ages.insert("Ada".to_string(), 36);     // adds or replaces
//     ages.get("Ada")                         // Some(&36)
//     ages.get("Bob")                         // None
//     ages["Bob"]                             // crashes: no such key
//     for (name, age) in &ages { }            // in no particular order!
//
// `insert` also tells you what was there before: `None` or `Some(old value)`.
//
// The order of a loop over a HashMap changes from run to run. If people or
// tests see the result, sort it.
//
// YOUR TASK: write the three functions.
//
// Check it:  cargo run -- check hash_maps
// Stuck?     cargo run -- hint hash_maps

use std::collections::HashMap;

/// The price of all items together. None if one of them has no price.
pub fn total(prices: &HashMap<String, u32>, items: &[&str]) -> Option<u32> {
    // TODO
    todo!("add up {items:?} with {} prices", prices.len())
}

/// Sets a price. Returns how much was added to the old price, which is
/// negative if the product got cheaper. None if the product is new.
pub fn set_price(prices: &mut HashMap<String, u32>, item: &str, price: u32) -> Option<i64> {
    // TODO
    todo!("set {item} to {price}, there are {} prices", prices.len())
}

/// Lines like "tea: 250", sorted by name.
pub fn price_list(prices: &HashMap<String, u32>) -> Vec<String> {
    // TODO: `lines.sort()` sorts a Vec of texts.
    todo!("list {} prices", prices.len())
}
