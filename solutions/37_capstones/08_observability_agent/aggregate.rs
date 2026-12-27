//! Adds samples up.

use crate::parse::Kind;
use crate::parse::{Sample, Series};
use std::collections::{BTreeMap, VecDeque};
use std::fmt::Write;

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
        let Sample { series, kind } = sample;
        let known = match kind {
            Kind::Count(_) => self.counters.contains_key(&series),
            Kind::Gauge(_) | Kind::GaugeChange(_) => self.gauges.contains_key(&series),
            Kind::Timer(_) => self.timers.contains_key(&series),
        };
        if !known && self.counters.len() + self.gauges.len() + self.timers.len() >= self.max_series
        {
            self.dropped += 1;
            return;
        }
        match kind {
            Kind::Count(n) => {
                let counter = self.counters.entry(series).or_default();
                counter.total += n;
                push(&mut counter.window, now, n);
            }
            Kind::Gauge(value) => {
                self.gauges.insert(series, value);
            }
            Kind::GaugeChange(change) => *self.gauges.entry(series).or_default() += change,
            Kind::Timer(ms) => {
                let timer = self.timers.entry(series).or_default();
                timer.count += 1;
                timer.sum_ms += ms;
                push(&mut timer.window, now, ms);
            }
        }
    }

    /// `None` if there is no such series, or for a percentile if the last
    /// minute has no samples. (The rate of a silent counter is 0.)
    pub fn query(&self, now: i64, series: &Series, query: Query) -> Option<f64> {
        match query {
            Query::Gauge => self.gauges.get(series).copied(),
            Query::Rate => {
                let sum: f64 = recent(&self.counters.get(series)?.window, now).sum();
                Some(sum / (WINDOW_MS as f64 / 1000.0))
            }
            Query::Percentile(p) => {
                let mut values: Vec<f64> = recent(&self.timers.get(series)?.window, now).collect();
                values.sort_by(f64::total_cmp);
                let rank = (p * values.len() as f64).ceil() as usize;
                // An index from 0. `saturating_sub` is for p = 0.
                values.get(rank.saturating_sub(1)).copied()
            }
        }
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
        let mut out = String::new();
        let mut last = String::new();
        // Writing into a String can't fail, so the results of `writeln!` are
        // ignored here.
        let mut head = |out: &mut String, name: &str, kind: &str| {
            if last != name {
                let _ = writeln!(out, "# TYPE {name} {kind}");
                last = name.to_string();
            }
        };
        for (series, counter) in &self.counters {
            let name = format!("{}_total", series.name);
            head(&mut out, &name, "counter");
            let _ = writeln!(out, "{name}{} {}", labels(series, None), counter.total);
        }
        for (series, value) in &self.gauges {
            head(&mut out, &series.name, "gauge");
            let _ = writeln!(out, "{}{} {value}", series.name, labels(series, None));
        }
        for (series, timer) in &self.timers {
            let name = format!("{}_seconds", series.name);
            head(&mut out, &name, "summary");
            for p in [0.5, 0.95] {
                if let Some(ms) = self.query(now, series, Query::Percentile(p)) {
                    let _ = writeln!(out, "{name}{} {}", labels(series, Some(p)), ms / 1000.0);
                }
            }
            let labels = labels(series, None);
            let _ = writeln!(out, "{name}_sum{labels} {}", timer.sum_ms / 1000.0);
            let _ = writeln!(out, "{name}_count{labels} {}", timer.count);
        }
        out
    }
}

fn push(window: &mut Window, now: i64, value: f64) {
    // Clean up while writing, so that memory stays small even if nobody ever
    // asks for this series.
    while window
        .front()
        .is_some_and(|(time, _)| *time <= now - WINDOW_MS)
    {
        window.pop_front();
    }
    if window.len() == MAX_WINDOW {
        window.pop_front();
    }
    window.push_back((now, value));
}

fn recent(window: &Window, now: i64) -> impl Iterator<Item = f64> {
    window
        .iter()
        .filter(move |(time, _)| *time > now - WINDOW_MS)
        .map(|(_, value)| *value)
}

fn labels(series: &Series, quantile: Option<f64>) -> String {
    let escape = |v: &str| {
        v.replace('\\', r"\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    };
    let mut all: Vec<_> = series
        .tags
        .iter()
        .map(|(key, value)| format!("{key}=\"{}\"", escape(value)))
        .collect();
    all.extend(quantile.map(|q| format!("quantile=\"{q}\"")));
    if all.is_empty() {
        String::new()
    } else {
        format!("{{{}}}", all.join(","))
    }
}
