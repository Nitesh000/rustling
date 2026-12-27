// structured_logging: Logs a machine can read (one possible solution)

use std::fmt;
use tracing::{error, info, info_span, warn};

#[derive(Debug, Clone)]
pub struct Order {
    pub id: u64,
    pub amount_cents: u64,
}

#[derive(Clone)]
pub struct Card {
    pub holder: String,
    pub number: String,
}

impl Card {
    fn last4(&self) -> &str {
        // `get` instead of `[..]`: a strange card number must not crash a payment.
        self.number
            .len()
            .checked_sub(4)
            .and_then(|i| self.number.get(i..))
            .unwrap_or("")
    }
}

// By hand, so that no `{:?}` anywhere in the program can print the number.
impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Card")
            .field("last4", &self.last4())
            .finish_non_exhaustive()
    }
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
    // The guard has a name: `let _ = ...` would leave the span immediately.
    let _guard = info_span!("pay", request_id, order_id = order.id).entered();
    info!(
        amount_cents = order.amount_cents,
        card_last4 = card.last4(),
        "payment started"
    );
    let result = gateway.charge(order, card);
    match &result {
        Ok(id) => info!(payment_id = %id, "payment accepted"),
        Err(e @ GatewayError::Declined) => warn!(error = %e, "payment failed"),
        Err(e @ GatewayError::Unavailable) => error!(error = %e, "payment failed"),
    }
    result
}
