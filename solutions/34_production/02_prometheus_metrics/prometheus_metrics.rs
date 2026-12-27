// prometheus_metrics: Metrics that don't lie (one possible solution)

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
        let _in_flight = InFlight::start(&self.in_flight);
        let start = (self.clock)();
        let result = handler();
        let took = (self.clock)() - start;
        // The route has a handful of values, the path has one per user.
        let status = result.as_ref().copied().unwrap_or(500).to_string();
        self.requests
            .with_label_values(&[req.method, req.route, &status])
            .inc();
        self.duration
            .with_label_values(&[req.method, req.route])
            .observe(took.as_secs_f64());
        result
    }

    /// The text that `GET /metrics` answers with.
    pub fn export(&self) -> prometheus::Result<String> {
        let mut out = Vec::new();
        TextEncoder::new().encode(&self.registry.gather(), &mut out)?;
        Ok(String::from_utf8(out).expect("the text format is UTF-8"))
    }
}

/// Counts one running request. `drop` runs on every way out: a normal return,
/// `?` and even a panic in the handler.
struct InFlight<'a>(&'a IntGauge);

impl<'a> InFlight<'a> {
    fn start(gauge: &'a IntGauge) -> Self {
        gauge.inc();
        InFlight(gauge)
    }
}

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.dec();
    }
}
