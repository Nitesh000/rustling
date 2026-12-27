use std::io::Write;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tracing_events::{GatewayError, Order, pay};

#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Pays an order of 1999 cents. Returns the result and all events.
fn run(answer: Result<String, GatewayError>) -> (bool, Vec<Value>) {
    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let order = Order { id: 17, amount_cents: 1999, card_number: "4111-1111-1111-1111".into() };
    let paid = tracing::subscriber::with_default(subscriber, || pay(&order, |_| answer));
    let text = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    assert!(!text.contains("4111"), "there is a card number in the log. That can cost a company a fortune:\n{text}");
    (paid, text.lines().map(|l| serde_json::from_str(l).unwrap()).collect())
}

#[track_caller]
fn check(event: &Value, level: &str, fields: Value) {
    assert_eq!(event["fields"], fields, "the message and fields of this event");
    assert_eq!(event["level"], level, "the level of {:?}", fields["message"]);
}

#[test]
fn a_successful_payment() {
    let (paid, events) = run(Ok("R-5".into()));
    assert!(paid);
    assert_eq!(events.len(), 2, "one event at the start and one at the end: {events:#?}");
    check(&events[0], "INFO", json!({"message": "payment started", "order_id": 17, "amount_cents": 1999}));
    check(&events[1], "INFO", json!({"message": "payment succeeded", "order_id": 17, "receipt": "R-5"}));
}

#[test]
fn a_declined_card_wakes_nobody_up() {
    let (paid, events) = run(Err(GatewayError::Declined { reason: "limit reached".into() }));
    assert!(!paid);
    assert_eq!(events.len(), 2);
    check(&events[1], "WARN", json!({"message": "payment declined", "order_id": 17, "reason": "limit reached"}));
}

#[test]
fn a_broken_service_is_an_error() {
    let (paid, events) = run(Err(GatewayError::Unreachable));
    assert!(!paid);
    assert_eq!(events.len(), 2);
    let error = "the payment service is unreachable";
    check(&events[1], "ERROR", json!({"message": "payment failed", "order_id": 17, "error": error}));
}
