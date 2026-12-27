use serde_json::{from_str, json, to_value};
use serde_shapes::{Amount, Body, Event};

fn read(json: &str) -> Event {
    from_str(json).unwrap_or_else(|e| panic!("this should be a valid event: {json}\nserde says: {e}"))
}

#[test]
fn the_type_selects_the_variant() {
    let e = read(r#"{"id": "e1", "type": "payment_received", "attempt": 3, "amount": 500}"#);
    assert_eq!(e, Event { id: "e1".into(), attempt: 3, body: Body::PaymentReceived { amount: Amount::Cents(500) } });
}

#[test]
fn the_amount_can_be_an_object() {
    let e = read(
        r#"{"id": "e2", "type": "refund", "amount": {"value": 5, "currency": "EUR"}, "reason": "broken", "attempt": 2}"#,
    );
    let amount = Amount::Full { value: 5, currency: "EUR".into() };
    assert_eq!(e.body, Body::Refund { amount, reason: "broken".into() });
}

#[test]
fn the_first_attempt_is_number_one() {
    let e = read(r#"{"id": "e1", "type": "payment_received", "amount": 500}"#);
    assert_eq!(e.attempt, 1, "a plain #[serde(default)] gives 0. Use a function of your own");
}

#[test]
fn new_types_do_not_break_us() {
    let e = read(r#"{"id": "e3", "type": "something_new", "color": "blue"}"#);
    assert_eq!(e.body, Body::Unknown);
    assert_eq!(e.id, "e3");
}

#[test]
fn a_known_type_with_wrong_fields_is_still_an_error() {
    let r = from_str::<Event>(r#"{"id": "e4", "type": "refund", "amount": 5}"#);
    assert!(r.is_err(), "a refund without a reason must not become `Unknown`: {r:?}");
    let r = from_str::<Event>(r#"{"id": "e5", "amount": 5}"#);
    assert!(r.is_err(), "an event without a type is broken: {r:?}");
}

#[test]
fn writes_the_flat_form_too() {
    let e = Event { id: "e1".into(), attempt: 1, body: Body::PaymentReceived { amount: Amount::Cents(500) } };
    assert_eq!(
        to_value(&e).unwrap(),
        json!({"id": "e1", "attempt": 1, "type": "payment_received", "amount": 500})
    );
}
