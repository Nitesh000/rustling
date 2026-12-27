//! The StatsD line format: `name:value|type|@rate|#tag:value,tag:value`.

/// What a number belongs to: a name and tags, sorted by key.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Series {
    pub name: String,
    pub tags: Vec<(String, String)>,
}

impl Series {
    pub fn new(name: &str, tags: &[(&str, &str)]) -> Self {
        let mut tags: Vec<_> = tags
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        tags.sort();
        Series {
            name: name.to_string(),
            tags,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Add this to the counter.
    Count(f64),
    /// The gauge has this value now.
    Gauge(f64),
    /// Change the gauge by this.
    GaugeChange(f64),
    /// Something took so many milliseconds.
    Timer(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub series: Series,
    pub kind: Kind,
}

/// Parses one line. `None` if anything is wrong with it.
///
/// - Types: `c` counter, `g` gauge, `ms` timer.
/// - Names and tag keys: letters a-z and A-Z, digits and `_`, not empty and not
///   starting with a digit. Programs like to send `.` and `-`, so these two are
///   replaced by `_`. Tag values may contain anything except `,` and `|`.
/// - A tag without `:` has an empty value. If a key comes twice, the first one
///   counts.
/// - Values are finite numbers. Counters and timers are never negative.
/// - A gauge with a sign, like `+3` or `-3`, is a change.
/// - `@0.1` means that the program sends only every tenth sample. So a counter
///   is divided by it. For other types it is ignored. It must be above 0 and at
///   most 1.
/// - The parts with `@` and `#` are optional, in any order. Anything else there
///   is an error.
pub fn parse_line(line: &str) -> Option<Sample> {
    todo!("parse {line}")
}
