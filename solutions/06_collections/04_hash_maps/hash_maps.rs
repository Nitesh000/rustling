// hash_maps: Prices by name (one possible solution)

use std::collections::HashMap;

/// The price of all items together. None if one of them has no price.
pub fn total(prices: &HashMap<String, u32>, items: &[&str]) -> Option<u32> {
    let mut sum = 0;
    for item in items {
        // `prices[*item]` would crash for an unknown item. `get` lets us decide.
        let Some(price) = prices.get(*item) else {
            return None;
        };
        sum += price;
    }
    Some(sum)
}

/// Sets a price. Returns how much was added to the old price, which is
/// negative if the product got cheaper. None if the product is new.
pub fn set_price(prices: &mut HashMap<String, u32>, item: &str, price: u32) -> Option<i64> {
    // `insert` returns the old value, so there is no need to look it up first.
    let old = prices.insert(item.to_string(), price)?;
    // Subtracting two u32 would crash for a lower price.
    Some(i64::from(price) - i64::from(old))
}

/// Lines like "tea: 250", sorted by name.
pub fn price_list(prices: &HashMap<String, u32>) -> Vec<String> {
    // Sort the names and not the finished lines: "tea: 1" and "tea bag: 1"
    // would change places, because a space comes before a colon.
    let mut names: Vec<&String> = prices.keys().collect();
    names.sort();
    let mut lines = Vec::new();
    for name in names {
        lines.push(format!("{name}: {}", prices[name]));
    }
    lines
}
