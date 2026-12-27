// no_std_core: Rust without an operating system
//
// A chip in a door lock has no files, no threads and often no heap. For such
// places a crate says `#![no_std]`. The standard library is really three:
//
//     core    needs nothing: Option, iterators, fmt, slices, integers
//     alloc   needs a heap: Vec, String, Box, format!, BTreeMap
//     std     needs an operating system: files, threads, time, HashMap
//
// `std` shows you all of them under one name. Without it you say where things
// come from. `core` is always there, `alloc` must be asked for:
//
//     extern crate alloc;
//     use alloc::vec::Vec;
//
// Many crates on crates.io do this, so that they work everywhere.
//
// YOUR TASK: this module worked in a normal program. Make it compile with
// `#![no_std]`. A heap is available, an operating system is not.
//
// Check it:  cargo run -- check no_std_core
// Stuck?     cargo run -- hint no_std_core

#![no_std]

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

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
pub fn parse(text: &str) -> Result<HashMap<String, Vec<i32>>, BadReading> {
    let mut sensors: HashMap<String, Vec<i32>> = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let bad = BadReading { line: i + 1 };
        let Some((name, value)) = line.split_once(' ') else { return Err(bad) };
        let Ok(value) = value.parse() else { return Err(bad) };
        sensors.entry(name.to_string()).or_default().push(value);
    }
    Ok(sensors)
}

/// One line for each sensor, sorted by name: `kitchen: 21..24`.
pub fn report(sensors: &HashMap<String, Vec<i32>>) -> String {
    let mut lines: Vec<String> = sensors
        .iter()
        .map(|(name, values)| {
            let low = values.iter().min().unwrap_or(&0);
            let high = values.iter().max().unwrap_or(&0);
            format!("{name}: {low}..{high}")
        })
        .collect();
    lines.sort();
    lines.join("\n")
}

/// The length of a vector (x, y), rounded down.
pub fn distance(x: i32, y: i32) -> u32 {
    let (x, y) = (f64::from(x), f64::from(y));
    (x * x + y * y).sqrt() as u32
}
