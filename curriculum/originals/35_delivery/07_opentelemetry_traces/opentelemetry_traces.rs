// opentelemetry_traces: Project: follow one order through the company
//
// One click in a shop can touch ten services. When it takes 5 seconds, which of
// them was slow? A trace answers that. It is a tree of spans, and a span is
// one piece of work with a start and an end:
//
//     POST /orders         shop      |------------------------|
//       charge_card        shop         |-------------------|
//         POST /payments   payments        |---------------|
//
// OpenTelemetry is the standard for it. The crate `tracing-opentelemetry` turns
// the spans of `tracing` into its spans, so our code only uses `tracing`. Some
// names of fields are special: `otel.name`, `otel.kind` ("server" for work that
// somebody asked for, "client" for asking somebody else) and
// `otel.status_code` ("ERROR").
//
// The tree must not break at the border between two services. So the caller
// sends its position in a header, and the other side continues from there:
//
//     traceparent: 00-<trace id>-<span id of the caller>-01
//
//     propagator.extract(&headers)          // headers -> Context
//     propagator.inject_context(&cx, &mut headers)   // Context -> headers
//     span.set_parent(cx)                   // from OpenTelemetrySpanExt
//     Span::current().context()             // the same trait: where are we now?
//
// `set_parent` works only as long as the span wasn't entered. It returns an
// error after that. So `#[instrument]` on `place_order` would be too late.
//
// YOUR TASK: write `place_order`.
//   1. A span named "POST /orders", kind server, with the attribute `order.id`.
//      Its parent comes from `headers`. Without (good) headers it starts a new
//      trace, and nothing fails.
//   2. In it a span "charge_card", kind client. Inside this one, call `payment`
//      with headers that lead back to "charge_card".
//   3. If the payment fails, both spans get the status ERROR, and the error is
//      returned.
//   4. Traces are read by many people and are stored for a long time. The number
//      of the credit card must not be in them, in no form.
//
// Check it:  cargo run -- check opentelemetry_traces
// Stuck?     cargo run -- hint opentelemetry_traces

use std::collections::HashMap;

use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::trace::{SdkTracerProvider, SpanExporter};
use tracing::Subscriber;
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
    // TODO: no spans yet
    let _ = (headers, order);
    payment(&Headers::new())
}
