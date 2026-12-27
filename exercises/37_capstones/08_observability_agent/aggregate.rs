//! Adds samples up.

use crate::parse::{Sample, Series};
use std::collections::{BTreeMap, VecDeque};

/// Rates and percentiles look back over the last minute. A sample from exactly
/// one minute ago is not part of it any more.
pub const WINDOW_MS: i64 = 60_000;
/// One series keeps at most this many samples in its window. If more arrive,
/// the oldest go.
pub const MAX_WINDOW: usize = 10_000;

type Window = VecDeque<(i64, f64)>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Query {
    /// The value of a gauge.
    Gauge,
    /// Counter: how much was added per second in the last minute.
    Rate,
    /// Timer: the value that this part of the samples of the last minute does
    /// not exceed, for example 0.95. In milliseconds.
    Percentile(f64),
}

#[derive(Debug, Default)]
struct Counter {
    total: f64,
    window: Window,
}

#[derive(Debug, Default)]
struct Timer {
    count: u64,
    sum_ms: f64,
    window: Window,
}

/// BTreeMaps, so that the export always has the same order.
#[derive(Debug)]
pub struct Aggregator {
    counters: BTreeMap<Series, Counter>,
    gauges: BTreeMap<Series, f64>,
    timers: BTreeMap<Series, Timer>,
    max_series: usize,
    /// Samples that were ignored because there were too many series.
    pub dropped: u64,
}

impl Aggregator {
    pub fn new(max_series: usize) -> Self {
        Aggregator {
            counters: BTreeMap::new(),
            gauges: BTreeMap::new(),
            timers: BTreeMap::new(),
            max_series,
            dropped: 0,
        }
    }

    /// Adds a sample. A gauge that is changed before it was set starts at 0.
    ///
    /// If there are already `max_series` series, counters, gauges and timers
    /// together, then samples for new ones are only counted in `dropped`. One
    /// program with a user id in a tag must not eat all the memory.
    pub fn record(&mut self, now: i64, sample: Sample) {
        todo!(
            "add {sample:?} at {now}, at most {} series",
            self.max_series
        )
    }

    /// `None` if there is no such series, or for a percentile if the last
    /// minute has no samples. (The rate of a silent counter is 0.)
    pub fn query(&self, now: i64, series: &Series, query: Query) -> Option<f64> {
        todo!("{query:?} of {series:?} at {now}")
    }

    /// The Prometheus text format, first all counters, then gauges, then timers,
    /// each sorted by series. Before the first series of a name comes a line
    /// with the type. Timers are in seconds:
    ///
    ///     # TYPE orders_total counter
    ///     orders_total{shop="berlin"} 3
    ///     # TYPE queue_length gauge
    ///     queue_length 42
    ///     # TYPE checkout_seconds summary
    ///     checkout_seconds{quantile="0.5"} 0.087
    ///     checkout_seconds{quantile="0.95"} 0.087
    ///     checkout_seconds_sum 0.087
    ///     checkout_seconds_count 1
    ///
    /// `quantile` comes after the other labels, and is left out if the last
    /// minute has no samples. In label values, `\`, `"` and line breaks are
    /// written as `\\`, `\"` and `\n`.
    pub fn render(&self, now: i64) -> String {
        todo!("export {self:?} at {now}")
    }
}
