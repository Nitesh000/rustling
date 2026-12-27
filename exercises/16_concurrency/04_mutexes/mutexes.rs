// mutexes: Selling the last ticket twice
//
// A `Mutex` protects a value that several threads change. `lock` waits until
// nobody else has the lock, and returns a guard. The guard gives access to the
// value, and unlocks the mutex when it is dropped:
//
//     let count = Mutex::new(5);
//     {
//         let mut n = count.lock().unwrap();
//         *n -= 1;
//     }                                  // unlocked here
//     *count.lock().unwrap() -= 1;       // locked for this statement only
//
// With `Arc<Mutex<T>>` many threads can own the same mutex.
//
// Every single access below is locked, and there is no data race. Still, the
// theater has sold the same seat to two people.
//
// YOUR TASK: repair `buy`. Think about what other threads can do between two
// lines. And keep in mind that `pay` talks to a bank: that takes seconds, and
// other customers must be able to buy tickets meanwhile.
//
// Check it:  cargo run -- check mutexes
// Stuck?     cargo run -- hint mutexes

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
        if self.left() < count {
            return Err(BuyError::SoldOut);
        }
        if !pay() {
            return Err(BuyError::PaymentFailed);
        }
        let mut left = self.left.lock().unwrap();
        *left = left.saturating_sub(count);
        Ok(())
    }
}
