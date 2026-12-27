// This file is finished.

use crate::visibility::Account;

/// True if the balance is the sum of all bookings.
pub fn is_consistent(account: &Account) -> bool {
    account.history().iter().sum::<i64>() == account.balance()
}
