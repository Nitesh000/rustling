// deadlocks: After you! No, after you! (one possible solution)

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
    // `approve` may be slow, so it runs before we lock anything.
    if !approve(amount) {
        // Report the same error as before when both rules are broken.
        return Err(if from.balance() < amount {
            TransferError::NotEnoughMoney
        } else {
            TransferError::NotApproved
        });
    }

    // Locking the same mutex twice on one thread blocks forever, too.
    if from.number == to.number {
        return if from.balance() < amount { Err(TransferError::NotEnoughMoney) } else { Ok(()) };
    }

    // The rule that makes a deadlock impossible: everybody locks the account
    // with the smaller number first. Then no two threads can each hold the lock
    // that the other one needs.
    let (mut source, mut target);
    if from.number < to.number {
        source = from.balance.lock().unwrap();
        target = to.balance.lock().unwrap();
    } else {
        target = to.balance.lock().unwrap();
        source = from.balance.lock().unwrap();
    }

    if *source < amount {
        return Err(TransferError::NotEnoughMoney);
    }
    *source -= amount;
    *target += amount;
    Ok(())
}
