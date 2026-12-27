// tracing_events: Logs that machines can read (one possible solution)

use std::fmt;

use tracing::{error, info, warn};

// No `Debug` for a type with a secret in it would be even better: then nobody
// can log it by accident. The crate `secrecy` helps with that.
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
    // Name the fields that you want. `?order` would log all of them, also the
    // ones that somebody adds next year.
    let order_id = order.id;
    info!(order_id, amount_cents = order.amount_cents, "payment started");
    match gateway(order) {
        Ok(receipt) => {
            info!(order_id, receipt, "payment succeeded");
            true
        }
        // Everyday life of a shop, and nothing that we could repair.
        Err(GatewayError::Declined { reason }) => {
            warn!(order_id, reason, "payment declined");
            false
        }
        Err(e) => {
            error!(order_id, error = %e, "payment failed");
            false
        }
    }
}
