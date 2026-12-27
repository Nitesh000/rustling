// structured_logging: Logs a machine can read
//
// A service writes millions of log lines, and people search them with
// questions like "all failed payments of order 42". That works when every
// value is a field of its own and the message is always the same text:
//
//     info!("user {id} logged in");              // hard to search
//     info!(user_id = id, "user logged in");     // user_id = 42 finds it
//
// A span adds its fields to every line that is written while it is entered,
// also to the lines of other modules and libraries:
//
//     let _guard = info_span!("import", file = name).entered();
//
// YOUR TASK: repair the logging of `pay`. The payment logic is right.
//
// 1. A span "pay" with the fields `request_id` and `order_id` covers it all.
// 2. Three messages, always exactly these: "payment started" with the fields
//    `amount_cents` and `card_last4`, "payment accepted" with `payment_id`,
//    and "payment failed" with `error`.
// 3. A declined card is normal life: level WARN. A gateway that is down must
//    wake somebody up: level ERROR.
// 4. The full card number never reaches the log, not even through `{:?}`.
//
// Check it:  cargo run -- check structured_logging
// Stuck?     cargo run -- hint structured_logging

use std::fmt;
use tracing::{error, info};

#[derive(Debug, Clone)]
pub struct Order {
    pub id: u64,
    pub amount_cents: u64,
}

#[derive(Debug, Clone)]
pub struct Card {
    pub holder: String,
    pub number: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GatewayError {
    Declined,
    Unavailable,
}

impl fmt::Display for GatewayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            GatewayError::Declined => "card declined",
            GatewayError::Unavailable => "gateway unavailable",
        })
    }
}

pub trait Gateway {
    /// Takes the money and returns the payment id.
    fn charge(&self, order: &Order, card: &Card) -> Result<String, GatewayError>;
}

pub fn pay(
    request_id: &str,
    order: &Order,
    card: &Card,
    gateway: &dyn Gateway,
) -> Result<String, GatewayError> {
    info!(
        "request {request_id}: order {} pays {} cents with {card:?}",
        order.id, order.amount_cents
    );
    let result = gateway.charge(order, card);
    match &result {
        Ok(id) => info!("order {} paid, payment id is {id}", order.id),
        Err(e) => error!("order {} failed: {e}", order.id),
    }
    result
}
