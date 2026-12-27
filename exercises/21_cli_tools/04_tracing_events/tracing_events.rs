// tracing_events: Logs that machines can read
//
// "Find all failed payments above 100 euros since Monday." With log lines made
// for people, that is a puzzle of regexes. The crate `tracing` writes events
// with FIELDS, and log systems can search and count them:
//
//     info!(user_id = 7, "login");             // a number stays a number
//     info!(user_id, "login");                 // short for user_id = user_id
//     warn!(error = %err, "can't connect");    // % uses Display, ? uses Debug
//
// The message is a fixed text, so that equal events can be counted. All that
// changes goes into fields. And the level decides who gets woken up:
//
//     error!  somebody must act      warn!  strange, but we continue
//     info!   normal milestones      debug! details for developers
//
// YOUR TASK: `pay` works, but its log is for people, and it contains card
// numbers. Log these events instead, each with the field `order_id`:
//
//     level  message              more fields
//     INFO   payment started      amount_cents
//     INFO   payment succeeded    receipt
//     WARN   payment declined     reason
//     ERROR  payment failed       error (the text of the GatewayError)
//
// The text of a decline comes from the bank and is safe to log.
//
// Check it:  cargo run -- check tracing_events
// Stuck?     cargo run -- hint tracing_events

use std::fmt;

use tracing::info;

#[derive(Debug)]
pub struct Order {
    pub id: u64,
    pub amount_cents: u64,
    pub card_number: String,
}

#[derive(Debug)]
pub enum GatewayError {
    /// The bank says no. That happens every day.
    Declined { reason: String },
    /// We can't reach the payment service.
    Unreachable,
}

impl fmt::Display for GatewayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GatewayError::Declined { reason } => write!(f, "declined: {reason}"),
            GatewayError::Unreachable => f.write_str("the payment service is unreachable"),
        }
    }
}

/// Pays an order. `gateway` returns the number of the receipt.
pub fn pay(order: &Order, gateway: impl FnOnce(&Order) -> Result<String, GatewayError>) -> bool {
    info!("Starting to pay {order:?}");
    match gateway(order) {
        Ok(receipt) => {
            info!("Order {} was paid, the receipt is {receipt} :-)", order.id);
            true
        }
        Err(e) => {
            info!("Error!!! {e:?} for {order:?}");
            false
        }
    }
}
