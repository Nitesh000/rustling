// prometheus_metrics: Metrics that don't lie
//
// Prometheus collects numbers from every server a few times per minute. There
// are three basic types:
//
//     counter    only goes up            requests served
//     gauge      goes up and down        requests running right now
//     histogram  counts into buckets     how long requests took
//
// Every different combination of label values becomes a time series of its
// own, and each one costs memory for as long as the server runs. By convention
// times are in seconds, and the default buckets go from 5 ms to 10 s.
//
// This code is in production. The team has four complaints:
//
//   - The monitoring server runs out of memory.
//   - The dashboard says that every request takes more than 10 seconds.
//   - "Requests in flight" goes up and up, although the servers are idle.
//   - During the last outage the error rate was 0 %.
//
// YOUR TASK: find the causes and repair `observe`. A handler that returns an
// error counts as status 500.
//
// Check it:  cargo run -- check prometheus_metrics
// Stuck?     cargo run -- hint prometheus_metrics

use prometheus::{
    Encoder, HistogramOpts, HistogramVec, IntCounterVec, IntGauge, Opts, Registry, TextEncoder,
};
use std::time::Duration;

pub struct Request<'a> {
    pub method: &'a str,
    /// What the client asked for, for example "/users/1234".
    pub path: &'a str,
    /// The route that matched, for example "/users/{id}".
    pub route: &'a str,
}

/// Returns the time since the program started. Tests bring their own.
pub type Clock = Box<dyn Fn() -> Duration + Send + Sync>;

pub struct HttpMetrics {
    registry: Registry,
    requests: IntCounterVec,
    duration: HistogramVec,
    in_flight: IntGauge,
    clock: Clock,
}

impl HttpMetrics {
    pub fn new(clock: Clock) -> prometheus::Result<Self> {
        let registry = Registry::new();
        let requests = IntCounterVec::new(
            Opts::new("http_requests_total", "Requests served."),
            &["method", "route", "status"],
        )?;
        let duration = HistogramVec::new(
            HistogramOpts::new("http_request_duration_seconds", "Time to answer a request."),
            &["method", "route"],
        )?;
        let in_flight = IntGauge::new("http_requests_in_flight", "Requests running right now.")?;
        registry.register(Box::new(requests.clone()))?;
        registry.register(Box::new(duration.clone()))?;
        registry.register(Box::new(in_flight.clone()))?;
        Ok(HttpMetrics {
            registry,
            requests,
            duration,
            in_flight,
            clock,
        })
    }

    /// Runs the handler of a request and records what happened. The handler
    /// returns the HTTP status or an error.
    pub fn observe<E>(
        &self,
        req: &Request,
        handler: impl FnOnce() -> Result<u16, E>,
    ) -> Result<u16, E> {
        self.in_flight.inc();
        let start = (self.clock)();
        let status = handler()?;
        let took = (self.clock)() - start;
        self.requests
            .with_label_values(&[req.method, req.path, &status.to_string()])
            .inc();
        self.duration
            .with_label_values(&[req.method, req.path])
            .observe(took.as_millis() as f64);
        self.in_flight.dec();
        Ok(status)
    }

    /// The text that `GET /metrics` answers with.
    pub fn export(&self) -> prometheus::Result<String> {
        let mut out = Vec::new();
        TextEncoder::new().encode(&self.registry.gather(), &mut out)?;
        Ok(String::from_utf8(out).expect("the text format is UTF-8"))
    }
}
