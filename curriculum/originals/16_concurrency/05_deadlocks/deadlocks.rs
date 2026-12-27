// deadlocks: After you! No, after you!
//
// The bank's server stops answering once or twice a week. There is no error and
// no load on the processor. A dump of the threads shows two of them in
// `transfer`, and both wait in `lock()`.
//
// YOUR TASK: find out how two transfers can block each other forever, and make
// that impossible. The rules of the bank stay the same:
//
//   - The sender needs enough money, and `approve` must agree to the amount.
//   - Nobody ever sees money that is on neither account or on both. So change
//     both balances while you hold both locks.
//
// Check it:  cargo run -- check deadlocks
// Stuck?     cargo run -- hint deadlocks

use std::sync::Mutex;

pub struct Account {
    /// Every account has a different number.
    pub number: u32,
    balance: Mutex<u64>,
}

impl Account {
    pub fn new(number: u32, balance: u64) -> Self {
        Self { number, balance: Mutex::new(balance) }
    }

    pub fn balance(&self) -> u64 {
        *self.balance.lock().unwrap()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    NotEnoughMoney,
    NotApproved,
}

/// Moves `amount` from one account to another. A transfer to the same account
/// follows the same rules and changes nothing.
pub fn transfer(
    from: &Account,
    to: &Account,
    amount: u64,
    approve: impl Fn(u64) -> bool,
) -> Result<(), TransferError> {
    let mut source = from.balance.lock().unwrap();
    if *source < amount {
        return Err(TransferError::NotEnoughMoney);
    }
    if !approve(amount) {
        return Err(TransferError::NotApproved);
    }
    let mut target = to.balance.lock().unwrap();
    *source -= amount;
    *target += amount;
    Ok(())
}
