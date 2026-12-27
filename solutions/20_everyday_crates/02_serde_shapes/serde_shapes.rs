// serde_shapes: Enums in JSON (one possible solution)

use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    #[serde(default = "first_attempt")]
    pub attempt: u32,
    // What all events share stays in one struct, and the JSON is still flat.
    #[serde(flatten)]
    pub body: Body,
}

fn first_attempt() -> u32 {
    1
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Body {
    PaymentReceived { amount: Amount },
    Refund { amount: Amount, reason: String },
    #[serde(other)]
    Unknown,
}

// `untagged` tries one variant after the other. Its error message only says
// that nothing matched, so prefer a tag when you design a format yourself.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Amount {
    /// Old events: only a number of cents.
    Cents(u64),
    /// New events: an object.
    Full { value: u64, currency: String },
}
