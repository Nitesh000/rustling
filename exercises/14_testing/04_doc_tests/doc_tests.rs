// doc_tests: Examples that can't go out of date
//
// Code blocks in `///` comments are examples and tests at the same time.
// `cargo test` compiles and runs each of them like a small program of a user,
// so it needs the full path: `use my_crate::my_function;`.
//
// A line that starts with `# ` runs, but readers don't see it. With that, an
// example can use `?` without showing the noise around it:
//
//     /// ```
//     /// let port: u16 = "8080".parse()?;
//     /// assert_eq!(port, 8080);
//     /// # Ok::<(), std::num::ParseIntError>(())
//     /// ```
//
// Words after the three backticks change the check: `should_panic`, `no_run`
// (compile only), `compile_fail` (must not compile).
//
// YOUR TASK: the functions are correct, but the documentation isn't.
//   1. Two examples are out of date or incomplete. Repair them. Keep the `?`.
//   2. `celsius` has no example. Write one with an `assert`.
//   3. The last example of `average` shows a panic. Say so.
//
// Check it:  cargo run -- check doc_tests
// Stuck?     cargo run -- hint doc_tests

/// Reads a temperature such as "21.5 C".
///
/// ```
/// use doc_tests::parse_reading;
///
/// let reading = parse_reading("21.5 C")?;
/// assert_eq!(reading, 21.5);
/// assert!(parse_reading("warm").is_err());
/// ```
pub fn parse_reading(text: &str) -> Result<f64, std::num::ParseFloatError> {
    text.trim_end_matches('C').trim().parse()
}

/// Converts Fahrenheit to Celsius.
pub fn celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

/// The average of all readings.
///
/// ```
/// use doc_tests::average;
///
/// assert_eq!(average(vec![20.0, 22.0]), 21.0);
/// ```
///
/// # Panics
///
/// If there are no readings:
///
/// ```
/// doc_tests::average(&[]);
/// ```
pub fn average(readings: &[f64]) -> f64 {
    assert!(!readings.is_empty(), "no readings");
    readings.iter().sum::<f64>() / readings.len() as f64
}
