use std::cell::RefCell;

use opentelemetry::trace::{SpanId, SpanKind, Status};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SpanData};
use opentelemetry_traces::{Headers, Order, place_order, subscriber};

const CARD: &str = "4111222233334444";

fn order() -> Order {
    Order { id: 77, card_number: CARD.into() }
}

/// Runs the code and returns the finished spans. Inner spans finish first.
fn record(code: impl FnOnce()) -> Vec<SpanData> {
    let exporter = InMemorySpanExporter::default();
    tracing::subscriber::with_default(subscriber(exporter.clone()), || {
        code();
        // Ask before the subscriber is dropped: that shuts the exporter down and empties it.
        exporter.get_finished_spans().unwrap()
    })
}

#[track_caller]
fn span<'a>(spans: &'a [SpanData], name: &str) -> &'a SpanData {
    let names: Vec<_> = spans.iter().map(|s| s.name.as_ref()).collect();
    spans
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no span {name:?}, only {names:?}"))
}

#[test]
fn an_order_makes_two_spans() {
    let spans = record(|| place_order(&Headers::new(), &order(), &|_| Ok(())).unwrap());
    assert_eq!(spans.len(), 2, "one for the request and one for the payment");
    let (request, charge) = (span(&spans, "POST /orders"), span(&spans, "charge_card"));
    assert_eq!(request.span_kind, SpanKind::Server);
    assert_eq!(charge.span_kind, SpanKind::Client);
    assert_eq!(
        request.parent_span_id,
        SpanId::INVALID,
        "without headers it is the root of a new trace"
    );
    assert_eq!(
        charge.parent_span_id,
        request.span_context.span_id(),
        "charge_card belongs to the request"
    );
    let id = request
        .attributes
        .iter()
        .find(|a| a.key.as_str() == "order.id")
        .expect("the attribute order.id");
    assert_eq!(id.value.as_str(), "77");
    for s in [request, charge] {
        assert_ne!(status(s), "error", "{} was fine", s.name);
    }
}

fn status(span: &SpanData) -> &'static str {
    if matches!(span.status, Status::Error { .. }) { "error" } else { "fine" }
}

#[test]
fn the_trace_of_the_caller_goes_on() {
    let parent = "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01";
    let headers = Headers::from([("traceparent".to_string(), parent.to_string())]);
    let spans = record(|| place_order(&headers, &order(), &|_| Ok(())).unwrap());
    let request = span(&spans, "POST /orders");
    assert_eq!(
        request.span_context.trace_id().to_string(),
        "0af7651916cd43dd8448eb211c80319c",
        "the trace of the caller"
    );
    assert_eq!(
        request.parent_span_id.to_string(),
        "b7ad6b7169203331",
        "the span of the caller is the parent"
    );
}

#[test]
fn the_next_service_learns_where_it_belongs() {
    let sent = RefCell::new(Headers::new());
    let spans = record(|| {
        let payment = |headers: &Headers| {
            sent.replace(headers.clone());
            Ok(())
        };
        place_order(&Headers::new(), &order(), &payment).unwrap();
    });
    let charge = &span(&spans, "charge_card").span_context;
    let wanted = format!("00-{}-{}-01", charge.trace_id(), charge.span_id());
    assert_eq!(
        sent.borrow().get("traceparent"),
        Some(&wanted),
        "trace id and span id of charge_card"
    );
}

#[test]
fn three_services_make_one_trace() {
    // The payment service of this company happens to run the same code.
    let spans = record(|| {
        let bank = |_: &Headers| Ok(());
        let payments = |headers: &Headers| place_order(headers, &order(), &bank);
        place_order(&Headers::new(), &order(), &payments).unwrap();
    });
    assert_eq!(spans.len(), 4);
    let trace = spans[0].span_context.trace_id();
    assert!(
        spans.iter().all(|s| s.span_context.trace_id() == trace),
        "all spans have the same trace id"
    );
    let roots = spans.iter().filter(|s| s.parent_span_id == SpanId::INVALID).count();
    assert_eq!(roots, 1, "one tree has one root");
}

#[test]
fn bad_headers_do_not_stop_an_order() {
    for bad in ["", "nonsense", "00-00000000000000000000000000000000-0000000000000000-01"] {
        let headers = Headers::from([("traceparent".to_string(), bad.to_string())]);
        let spans = record(|| {
            place_order(&headers, &order(), &|_| Ok(())).expect("the order itself is fine")
        });
        assert_eq!(
            span(&spans, "POST /orders").parent_span_id,
            SpanId::INVALID,
            "{bad:?} starts a new trace"
        );
    }
    // Nobody records traces here at all.
    place_order(&Headers::new(), &order(), &|_| Ok(())).expect("orders work without tracing");
}

#[test]
fn failures_are_red() {
    let spans = record(|| {
        let answer = place_order(&Headers::new(), &order(), &|_| Err("card refused".into()));
        assert_eq!(answer, Err("card refused".to_string()), "the caller gets the error");
    });
    for name in ["charge_card", "POST /orders"] {
        assert_eq!(
            status(span(&spans, name)),
            "error",
            "people search for red spans first, and {name} is not"
        );
    }
}

#[test]
fn the_card_number_stays_secret() {
    let refuse = |_: &Headers| Err(format!("card {CARD} refused"));
    let spans = record(|| {
        place_order(&Headers::new(), &order(), &|_| Ok(())).unwrap();
        place_order(&Headers::new(), &order(), &refuse).unwrap_err();
    });
    assert!(!spans.is_empty(), "no spans");
    let everything = format!("{spans:?}");
    assert!(
        !everything.contains(CARD),
        "the card number is in a trace. Errors of others can contain it too"
    );
}
