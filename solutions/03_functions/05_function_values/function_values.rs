// function_values: Functions as values (one possible solution)

/// No discount: the price stays as it is.
pub fn full_price(cents: u32) -> u32 {
    cents
}

/// 50 percent off. Half cents are dropped.
pub fn half_price(cents: u32) -> u32 {
    cents / 2
}

/// 10 euros (1000 cents) off, but a price never goes below 0.
pub fn ten_euros_off(cents: u32) -> u32 {
    // `cents - 1000` would crash for a small price. This stops at 0 instead. It is
    // a short form of `if cents > 1000 { cents - 1000 } else { 0 }`.
    cents.saturating_sub(1000)
}

/// Finds the discount for the code that a customer typed in:
/// "HALF" is `half_price`, "TEN" is `ten_euros_off`, all others `full_price`.
pub fn discount_for(code: &str) -> fn(u32) -> u32 {
    // No brackets after the names: we return the functions, we don't run them.
    // A new discount needs one new function and one new line here.
    match code {
        "HALF" => half_price,
        "TEN" => ten_euros_off,
        _ => full_price,
    }
}

/// Uses the discount on each of the prices and adds up the results.
pub fn total(prices: [u32; 3], discount: fn(u32) -> u32) -> u32 {
    let mut sum = 0;
    for price in prices {
        sum += discount(price);
    }
    sum
}

/// Uses the same discount several times, each time on the result before.
pub fn repeated(discount: fn(u32) -> u32, times: u32, price: u32) -> u32 {
    let mut price = price;
    // We only need the number of rounds. `_` says that we don't use the counter.
    for _ in 0..times {
        price = discount(price);
    }
    price
}
