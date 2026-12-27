// idempotency_keys: Charged twice (one possible solution)

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::OnceCell;

#[derive(Debug, Clone, PartialEq)]
pub enum PayError {
    KeyReused,
    Bank(String),
}

pub trait Bank {
    /// Takes the money and returns a receipt.
    fn charge(&self, cents: u64) -> impl Future<Output = Result<String, PayError>> + Send;
}

pub struct Payments<B> {
    bank: B,
    purchases: Mutex<HashMap<String, Purchase>>,
}

struct Purchase {
    cents: u64,
    /// Empty until the bank has said yes.
    receipt: Arc<OnceCell<String>>,
}

impl<B: Bank> Payments<B> {
    pub fn new(bank: B) -> Self {
        Payments {
            bank,
            purchases: Mutex::default(),
        }
    }

    pub async fn pay(&self, key: &str, cents: u64) -> Result<String, PayError> {
        // Looking and inserting happen under one lock, so nobody can get in
        // between. The block ends the lock before the slow part.
        let cell = {
            let mut purchases = self.purchases.lock().unwrap();
            let purchase = purchases
                .entry(key.to_string())
                .or_insert_with(|| Purchase {
                    cents,
                    receipt: Arc::default(),
                });
            if purchase.cents != cents {
                return Err(PayError::KeyReused);
            }
            purchase.receipt.clone()
        };
        // One caller charges, the others wait for its receipt. A real service
        // keeps this in its database and removes old keys after a day or so.
        cell.get_or_try_init(|| self.bank.charge(cents))
            .await
            .cloned()
    }
}
