// function_values: Functions as values
//
// A function is a value too. You can store it, pass it to another function, and
// return it. Its type is written like a signature without names:
//
//     fn add_one(n: u32) -> u32 { n + 1 }
//
//     fn twice(work: fn(u32) -> u32, n: u32) -> u32 {
//         work(work(n))
//     }
//
//     twice(add_one, 5)        // 7
//
// The brackets make the difference: `add_one` is the function itself, and
// `add_one(5)` runs it and gives you the result.
//
// YOUR TASK: a small project, the prices of a shop. Each discount is a function
// from the old price to the new price, both in cents. So the rest of the shop
// doesn't need to know which discounts exist.
//
// Check it:  cargo run -- check function_values
// Stuck?     cargo run -- hint function_values

/// No discount: the price stays as it is.
pub fn full_price(cents: u32) -> u32 {
    cents
}

/// 50 percent off. Half cents are dropped.
pub fn half_price(cents: u32) -> u32 {
    // TODO
    todo!("half of {cents}")
}

/// 10 euros (1000 cents) off, but a price never goes below 0.
pub fn ten_euros_off(cents: u32) -> u32 {
    // TODO
    todo!("{cents} minus 1000")
}

/// Finds the discount for the code that a customer typed in:
/// "HALF" is `half_price`, "TEN" is `ten_euros_off`, all others `full_price`.
pub fn discount_for(code: &str) -> fn(u32) -> u32 {
    // TODO
    todo!("the function for the code {code}")
}

/// Uses the discount on each of the prices and adds up the results.
pub fn total(prices: [u32; 3], discount: fn(u32) -> u32) -> u32 {
    // TODO: this ignores the discount.
    let _ = discount;
    let mut sum = 0;
    for price in prices {
        sum += price;
    }
    sum
}

/// Uses the same discount several times, each time on the result before.
pub fn repeated(discount: fn(u32) -> u32, times: u32, price: u32) -> u32 {
    // TODO
    let _ = discount;
    todo!("{times} discounts on {price}")
}
