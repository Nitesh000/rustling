// no_std_core: Rust without an operating system (one possible solution)

#![no_std]

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::error::Error;
use core::fmt;

#[derive(Debug, PartialEq)]
pub struct BadReading {
    pub line: usize,
}

impl fmt::Display for BadReading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {} is not a reading", self.line)
    }
}

impl Error for BadReading {}

/// Reads lines like `kitchen 21` and collects the values of each sensor.
// A HashMap needs random numbers from the operating system, against attacks
// with chosen keys. That is why it isn't in `alloc`. A BTreeMap only compares.
pub fn parse(text: &str) -> Result<BTreeMap<String, Vec<i32>>, BadReading> {
    let mut sensors: BTreeMap<String, Vec<i32>> = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        let bad = BadReading { line: i + 1 };
        let Some((name, value)) = line.split_once(' ') else { return Err(bad) };
        let Ok(value) = value.parse() else { return Err(bad) };
        sensors.entry(name.to_string()).or_default().push(value);
    }
    Ok(sensors)
}

/// One line for each sensor, sorted by name: `kitchen: 21..24`.
pub fn report(sensors: &BTreeMap<String, Vec<i32>>) -> String {
    // A BTreeMap is always sorted by key, so there is nothing left to sort.
    let lines: Vec<String> = sensors
        .iter()
        .map(|(name, values)| {
            let low = values.iter().min().unwrap_or(&0);
            let high = values.iter().max().unwrap_or(&0);
            format!("{name}: {low}..{high}")
        })
        .collect();
    lines.join("\n")
}

/// The length of a vector (x, y), rounded down.
pub fn distance(x: i32, y: i32) -> u32 {
    // `f64::sqrt` comes from the math library of the system. Whole numbers have
    // their own root in core, and it is exact.
    let (x, y) = (u64::from(x.unsigned_abs()), u64::from(y.unsigned_abs()));
    (x * x + y * y).isqrt() as u32 // at most 2^31 * 1.42, so it fits
}
