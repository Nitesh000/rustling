// closures: Functions that remember
//
// A closure is a small function without a name. It can use the variables
// around it, and a normal `fn` can't do that:
//
//     let limit = 10;
//     let is_big = |n: u32| n > limit;
//     is_big(12)    // true
//
// Normally a closure only borrows `limit`. If the closure lives longer than
// the variable, it has to own it. `move` does that: `move |n| n > limit`.
//
// YOUR TASK: repair the first two functions and write the third one. Read the
// errors carefully: the compiler tells you nearly everything.
//
// Check it:  cargo run -- check closures
// Stuck?     cargo run -- hint closures

/// Returns a function that takes `percent` off a price.
pub fn make_discount(percent: u32) -> impl Fn(u32) -> u32 {
    |cents| cents - cents * percent / 100
}

/// Keeps only the prices that are not above `budget`.
pub fn affordable(mut prices: Vec<u32>, budget: u32) -> Vec<u32> {
    fn fits(price: &u32) -> bool {
        *price <= budget
    }
    prices.retain(fits);
    prices
}

/// Sorts the prices by their distance from `target`, the nearest first. Prices
/// with the same distance keep their order.
pub fn nearest_first(prices: &mut [u32], target: u32) {
    // Useful: `sort_by_key` takes a closure, and `a.abs_diff(b)` is the distance.
    todo!("sort {prices:?} around {target}")
}
