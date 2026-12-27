// custom_errors: Errors with a name (one possible solution)

use std::fmt;

/// Amounts are in cents.
#[derive(Debug, PartialEq)]
pub enum WithdrawError {
    /// "account is frozen"
    Frozen,
    /// "daily limit is 50000 cents"
    OverLimit { limit: u64 },
    /// "not enough money: 250 cents are missing"
    NotEnough { missing: u64 },
}

impl fmt::Display for WithdrawError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            WithdrawError::Frozen => write!(f, "account is frozen"),
            WithdrawError::OverLimit { limit } => write!(f, "daily limit is {limit} cents"),
            WithdrawError::NotEnough { missing } => {
                write!(f, "not enough money: {missing} cents are missing")
            }
        }
    }
}

// Empty, but not useless: now the type works with everything that expects an
// error, such as `Box<dyn Error>` and the crates anyhow and thiserror.
impl std::error::Error for WithdrawError {}

pub struct Account {
    pub balance: u64,
    pub frozen: bool,
    pub daily_limit: u64,
}

impl Account {
    /// Takes money out and returns the new balance.
    ///
    /// If several things are wrong, the first variant of `WithdrawError` wins.
    /// After an error, the balance is the same as before.
    pub fn withdraw(&mut self, amount: u64) -> Result<u64, WithdrawError> {
        if self.frozen {
            return Err(WithdrawError::Frozen);
        }
        if amount > self.daily_limit {
            return Err(WithdrawError::OverLimit { limit: self.daily_limit });
        }
        if amount > self.balance {
            return Err(WithdrawError::NotEnough { missing: amount - self.balance });
        }
        // Change the account only after all checks.
        self.balance -= amount;
        Ok(self.balance)
    }
}
