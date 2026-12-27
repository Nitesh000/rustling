// idempotency_keys: Charged twice
//
// A customer taps "Pay", the network fails, and the app sends the request
// again. Did the first one arrive? Nobody knows. So the app creates one random
// key per purchase and sends it with every attempt. The server promises: the
// same key is charged at most once, and every attempt gets the same receipt.
//
// This server has the idea, but customers with an impatient app were charged
// twice. And one app used a single key for all of its purchases. It got the
// receipt of the first one every time.
//
// YOUR TASK: repair `pay`.
//
// 1. Requests with the same key at the same time cause one charge, and all of
//    them get its receipt.
// 2. Requests with different keys don't wait for each other.
// 3. When the bank fails, the key stays usable: the next attempt tries again.
//    The same if the first request is cancelled while it waits.
// 4. A key belongs to the first amount it was used with. With another amount
//    the answer is `PayError::KeyReused`, and nothing is charged.
//
// Check it:  cargo run -- check idempotency_keys
// Stuck?     cargo run -- hint idempotency_keys

use std::collections::HashMap;
use std::sync::Mutex;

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
    receipts: Mutex<HashMap<String, String>>,
}

impl<B: Bank> Payments<B> {
    pub fn new(bank: B) -> Self {
        Payments {
            bank,
            receipts: Mutex::default(),
        }
    }

    pub async fn pay(&self, key: &str, cents: u64) -> Result<String, PayError> {
        if let Some(receipt) = self.receipts.lock().unwrap().get(key) {
            return Ok(receipt.clone());
        }
        let receipt = self.bank.charge(cents).await?;
        self.receipts
            .lock()
            .unwrap()
            .insert(key.to_string(), receipt.clone());
        Ok(receipt)
    }
}
