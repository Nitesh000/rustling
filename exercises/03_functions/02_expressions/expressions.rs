// expressions: The semicolon that eats your result
//
// A block in braces has a value: its last line, if that has no semicolon. This
// is true for functions, for `if`, and for a plain block:
//
//     fn double(n: i32) -> i32 {
//         n * 2                    // the result
//     }
//
// With a semicolon, the line becomes a statement. It is calculated, and the
// result is thrown away. The block then has the value `()`, which means
// "nothing". That is why Rust often says: expected `i32`, found `()`.
//
// `return` leaves a function at once, from anywhere:
//
//     if n < 0 { return 0; }
//
// From here on, many exercises are checked by tests. A test calls your
// functions and compares the results with the right ones. They are in tests.rs.
// You can read them, but you don't need to change them.
//
// YOUR TASK: repair the three functions.
//
// Check it:  cargo run -- check expressions
// Stuck?     cargo run -- hint expressions

/// Converts a temperature from Celsius to Fahrenheit.
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0;
}

/// Returns the bigger one of two numbers.
pub fn bigger(a: i32, b: i32) -> i32 {
    if a > b {
        a
    }
    b
}

/// A parcel costs 5 euros plus 2 euros per kilogram. From 100 euros of order
/// value on, shipping is free.
pub fn shipping_cost(kilograms: u32, order_value: u32) -> u32 {
    let cost = {
        let base = 5;
        base + kilograms * 2;
    };
    if order_value >= 100 { 0 } else { cost }
}
