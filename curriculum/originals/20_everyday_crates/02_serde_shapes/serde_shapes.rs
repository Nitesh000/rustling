// serde_shapes: Enums in JSON
//
// JSON has no enums, so every API invents its own way to say "one of these".
// serde can read the usual ones. For `enum Shape { Circle { r: u32 } }`:
//
//     (nothing)                  {"Circle": {"r": 1}}
//     #[serde(tag = "kind")]     {"kind": "Circle", "r": 1}
//     #[serde(untagged)]         {"r": 1}      the first variant that fits wins
//
// More attributes that you will meet at work:
//
//     #[serde(default)]          a missing field gets its Default value
//     #[serde(flatten)]          the fields of an inner value, one level up
//     #[serde(other)]            the variant for all tags that we don't know
//
// YOUR TASK: a payment service sends events like these. Add the attributes, so
// that they become `Event` values. You don't need to change any field.
//
//     {"id": "e1", "type": "payment_received", "amount": 500}
//     {"id": "e2", "type": "refund", "amount": {"value": 5, "currency": "EUR"},
//      "reason": "broken", "attempt": 2}
//     {"id": "e3", "type": "something_new", "color": "blue"}
//
// The attempt is 1 if it is missing. The third event must not be an error: the
// service adds new types without asking us.
//
// Check it:  cargo run -- check serde_shapes
// Stuck?     cargo run -- hint serde_shapes

use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub attempt: u32,
    pub body: Body,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub enum Body {
    PaymentReceived { amount: Amount },
    Refund { amount: Amount, reason: String },
    Unknown,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub enum Amount {
    /// Old events: only a number of cents.
    Cents(u64),
    /// New events: an object.
    Full { value: u64, currency: String },
}
