use serde_json::Value;
use std::io;
use std::sync::{Arc, Mutex};
use structured_logging::*;

struct FakeGateway(Result<&'static str, GatewayError>);

impl Gateway for FakeGateway {
    fn charge(&self, _: &Order, _: &Card) -> Result<String, GatewayError> {
        tracing::info!("connecting to the bank"); // a line from "another library"
        self.0.clone().map(String::from)
    }
}

#[derive(Clone, Default)]
struct Memory(Arc<Mutex<Vec<u8>>>);

impl io::Write for Memory {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn card() -> Card {
    Card {
        holder: "Ada Byron".into(),
        number: "4111222233334444".into(),
    }
}

/// Runs one payment and returns the raw log and its parsed lines.
fn log_of(answer: Result<&'static str, GatewayError>) -> (String, Vec<Value>) {
    let memory = Memory::default();
    let writer = memory.clone();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_writer(move || writer.clone())
        .finish();
    let order = Order {
        id: 42,
        amount_cents: 1999,
    };
    let result = tracing::subscriber::with_default(subscriber, || {
        pay("req-7", &order, &card(), &FakeGateway(answer.clone()))
    });
    assert_eq!(
        result,
        answer.map(String::from),
        "pay must still return the gateway's answer"
    );
    let raw = String::from_utf8(memory.0.lock().unwrap().clone()).unwrap();
    let lines = raw
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    (raw, lines)
}

fn find<'a>(lines: &'a [Value], message: &str) -> &'a Value {
    let hits: Vec<_> = lines
        .iter()
        .filter(|l| l["fields"]["message"] == message)
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "expected exactly one line with the message {message:?}, got the log\n{lines:#?}"
    );
    hits[0]
}

#[test]
fn a_payment_logs_fields_not_sentences() {
    let (_, lines) = log_of(Ok("pay_1"));
    let started = find(&lines, "payment started");
    assert_eq!(
        started["fields"]["amount_cents"], 1999,
        "amount_cents is a number, so that logs can be summed up"
    );
    assert_eq!(started["fields"]["card_last4"], "4444");
    assert_eq!(
        find(&lines, "payment accepted")["fields"]["payment_id"],
        "pay_1"
    );
}

#[test]
fn every_line_belongs_to_the_request() {
    let (_, lines) = log_of(Ok("pay_1"));
    assert_eq!(
        lines.len(),
        3,
        "started, one line of the gateway, accepted: {lines:#?}"
    );
    for line in &lines {
        let span = &line["span"];
        assert_eq!(
            span["name"], "pay",
            "this line is outside of the span: {line}"
        );
        assert_eq!(
            span["request_id"], "req-7",
            "without the request id nobody can follow one request: {line}"
        );
        assert_eq!(span["order_id"], 42, "{line}");
    }
}

#[test]
fn a_declined_card_is_a_warning() {
    let (_, lines) = log_of(Err(GatewayError::Declined));
    let failed = find(&lines, "payment failed");
    assert_eq!(
        failed["level"], "WARN",
        "nobody should be woken up because a customer has no money"
    );
    assert_eq!(failed["fields"]["error"], "card declined");
}

#[test]
fn a_dead_gateway_is_an_error() {
    let (_, lines) = log_of(Err(GatewayError::Unavailable));
    let failed = find(&lines, "payment failed");
    assert_eq!(failed["level"], "ERROR");
    assert_eq!(failed["fields"]["error"], "gateway unavailable");
}

#[test]
fn the_card_number_stays_out() {
    for answer in [Ok("pay_1"), Err(GatewayError::Declined)] {
        let (raw, _) = log_of(answer);
        assert!(
            !raw.contains("411122223333"),
            "the log contains the full card number:\n{raw}"
        );
    }
    let debug = format!("{:?}", card());
    assert!(
        !debug.contains("411122223333"),
        "{{:?}} of a card shows its number, and one day somebody will log it: {debug}"
    );
}
