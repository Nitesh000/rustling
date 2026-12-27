// doc_tests: Examples that can't go out of date (one possible solution)

// The hidden line `# Ok::<...>(())` turns the example into a function that
// returns a `Result`, so `?` works and readers see only what matters.

/// Reads a temperature such as "21.5 C".
///
/// ```
/// use doc_tests::parse_reading;
///
/// let reading = parse_reading("21.5 C")?;
/// assert_eq!(reading, 21.5);
/// assert!(parse_reading("warm").is_err());
/// # Ok::<(), std::num::ParseFloatError>(())
/// ```
pub fn parse_reading(text: &str) -> Result<f64, std::num::ParseFloatError> {
    text.trim_end_matches('C').trim().parse()
}

/// Converts Fahrenheit to Celsius.
///
/// ```
/// use doc_tests::celsius;
///
/// assert_eq!(celsius(32.0), 0.0); // water freezes
/// assert_eq!(celsius(212.0), 100.0); // water boils
/// ```
pub fn celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

/// The average of all readings.
///
/// ```
/// use doc_tests::average;
///
/// assert_eq!(average(&[20.0, 22.0]), 21.0);
/// ```
///
/// # Panics
///
/// If there are no readings:
///
/// ```should_panic
/// doc_tests::average(&[]);
/// ```
pub fn average(readings: &[f64]) -> f64 {
    assert!(!readings.is_empty(), "no readings");
    readings.iter().sum::<f64>() / readings.len() as f64
}
