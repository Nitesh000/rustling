// custom_errors: Errors with a name
//
// `Result<_, String>` is fine for a quick program. But a caller who wants to
// react to an error would have to read its text, and breaks when somebody
// corrects a typo in it. An enum is better: one variant for each thing that
// can go wrong, with the data that belongs to it.
//
// Two traits make it a real error type. `Display` is the message for people:
//
//     impl fmt::Display for DoorError {
//         fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//             match self {
//                 DoorError::Jammed => write!(f, "the door is jammed"),
//             }
//         }
//     }
//     impl std::error::Error for DoorError {}    // nothing to write here
//
// By custom, messages start with a small letter and have no full stop at the
// end, because they often become part of a longer sentence.
//
// YOUR TASK: write `Display` and `Error` for `WithdrawError`, and `withdraw`.
//
// Check it:  cargo run -- check custom_errors
// Stuck?     cargo run -- hint custom_errors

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

// TODO: Display and Error for WithdrawError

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
        // TODO
        todo!("take {amount} from {}", self.balance)
    }
}
