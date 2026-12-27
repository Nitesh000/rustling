// opentelemetry_traces: Project: follow one order through the company (one possible solution)

use std::collections::HashMap;

use opentelemetry::propagation::TextMapPropagator;
use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::{SdkTracerProvider, SpanExporter};
use tracing::field::Empty;
use tracing::{Span, Subscriber, info_span};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

pub type Headers = HashMap<String, String>;

#[derive(Debug)]
pub struct Order {
    pub id: u64,
    pub card_number: String,
}

/// Connects `tracing` with OpenTelemetry. In production the exporter sends the
/// spans to a collector, in packs (`with_batch_exporter`). In the tests it keeps
/// them in memory.
pub fn subscriber(exporter: impl SpanExporter + 'static) -> impl Subscriber + Send + Sync {
    let provider = SdkTracerProvider::builder().with_simple_exporter(exporter).build();
    let layer = tracing_opentelemetry::layer().with_tracer(provider.tracer("shop"));
    tracing_subscriber::registry().with(layer)
}

/// `payment` calls another service. It gets the headers to send along.
pub fn place_order(
    headers: &Headers,
    order: &Order,
    payment: &dyn Fn(&Headers) -> Result<(), String>,
) -> Result<(), String> {
    // A field that is filled in later must be named here already, as `Empty`.
    // Only the id goes in. `?order` would write down the card number.
    let span = info_span!(
        "place_order",
        otel.name = "POST /orders",
        otel.kind = "server",
        otel.status_code = Empty,
        order.id = order.id,
    );
    // Bad headers give an empty context, and the span becomes the start of a
    // new trace. An error here only means that nobody records traces. A
    // customer must never lose an order because of that.
    let _ = span.set_parent(TraceContextPropagator::new().extract(headers));
    span.in_scope(|| finish(charge_card(payment)))
}

fn charge_card(payment: &dyn Fn(&Headers) -> Result<(), String>) -> Result<(), String> {
    // The parent is the span that is active now: "POST /orders".
    let span = info_span!("charge_card", otel.kind = "client", otel.status_code = Empty);
    span.in_scope(|| {
        let mut headers = Headers::new();
        TraceContextPropagator::new().inject_context(&Span::current().context(), &mut headers);
        finish(payment(&headers))
    })
}

/// Marks the current span if the work in it has failed. The text of the error
/// stays out: it comes from another service, and who knows what is in it.
fn finish(result: Result<(), String>) -> Result<(), String> {
    if result.is_err() {
        Span::current().record("otel.status_code", "ERROR");
    }
    result
}
