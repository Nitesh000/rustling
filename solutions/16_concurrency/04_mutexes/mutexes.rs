// mutexes: Selling the last ticket twice (one possible solution)

use std::sync::Mutex;

#[derive(Debug, PartialEq, Eq)]
pub enum BuyError {
    SoldOut,
    PaymentFailed,
}

pub struct TicketOffice {
    left: Mutex<u32>,
}

impl TicketOffice {
    pub fn new(tickets: u32) -> Self {
        Self { left: Mutex::new(tickets) }
    }

    /// How many tickets can be bought right now.
    pub fn left(&self) -> u32 {
        *self.left.lock().unwrap()
    }

    /// Buys `count` tickets. `pay` returns whether the payment worked. Nobody pays
    /// if there are not enough tickets, and nobody loses a ticket if the payment
    /// fails.
    pub fn buy(&self, count: u32, pay: impl FnOnce() -> bool) -> Result<(), BuyError> {
        // Check and change belong together, under one lock. Anything we learned
        // before unlocking may be wrong a moment later.
        {
            let mut left = self.left.lock().unwrap();
            *left = left.checked_sub(count).ok_or(BuyError::SoldOut)?;
        }

        // The tickets are reserved, so the slow part needs no lock.
        if pay() {
            Ok(())
        } else {
            *self.left.lock().unwrap() += count;
            Err(BuyError::PaymentFailed)
        }
    }
}
