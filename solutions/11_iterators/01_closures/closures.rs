// closures: Functions that remember (one possible solution)

/// Returns a function that takes `percent` off a price.
pub fn make_discount(percent: u32) -> impl Fn(u32) -> u32 {
    // `percent` is gone when this function ends. The closure lives on, so it
    // needs its own copy.
    move |cents| cents - cents * percent / 100
}

/// Keeps only the prices that are not above `budget`.
pub fn affordable(mut prices: Vec<u32>, budget: u32) -> Vec<u32> {
    // A `fn` never sees the variables around it, not even inside another
    // function. A closure does. It ends before `budget`, so no `move`.
    prices.retain(|price| *price <= budget);
    prices
}

/// Sorts the prices by their distance from `target`, the nearest first. Prices
/// with the same distance keep their order.
pub fn nearest_first(prices: &mut [u32], target: u32) {
    // `sort_by_key` is stable: equal keys keep their order.
    prices.sort_by_key(|price| price.abs_diff(target));
}
