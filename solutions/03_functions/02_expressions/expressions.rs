// expressions: The semicolon that eats your result (one possible solution)

/// Converts a temperature from Celsius to Fahrenheit.
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

/// Returns the bigger one of two numbers.
pub fn bigger(a: i32, b: i32) -> i32 {
    // The whole `if` is the last expression, so its value is the result.
    // `if a > b { return a; }` followed by `b` works too.
    if a > b { a } else { b }
}

/// A parcel costs 5 euros plus 2 euros per kilogram. From 100 euros of order
/// value on, shipping is free.
pub fn shipping_cost(kilograms: u32, order_value: u32) -> u32 {
    let cost = {
        let base = 5;
        base + kilograms * 2
    };
    if order_value >= 100 { 0 } else { cost }
}
