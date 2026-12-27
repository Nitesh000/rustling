// enums: A new way to pay (one possible solution)

#[derive(Debug)]
pub enum Payment {
    Cash,
    Card { last_digits: String },
    Transfer(String),
    Voucher { code: String, worth: u64 },
}

/// The line on the receipt: "cash", "card ending in 1234",
/// "transfer from <account>" or "voucher <code>".
pub fn receipt_line(payment: &Payment) -> String {
    match payment {
        Payment::Cash => "cash".to_string(),
        Payment::Card { last_digits } => format!("card ending in {last_digits}"),
        Payment::Transfer(account) => format!("transfer from {account}"),
        Payment::Voucher { code, .. } => format!("voucher {code}"),
    }
}

/// What the payment costs us, in cents. Cards cost 1 percent, rounded down.
/// Everything else is free.
pub fn fee(payment: &Payment, amount: u64) -> u64 {
    match payment {
        Payment::Card { .. } => amount / 100,
        Payment::Cash | Payment::Transfer(_) | Payment::Voucher { .. } => 0,
    }
}

/// What the customer still has to pay after this payment, in cents. A voucher
/// covers only what it is worth. All other payments cover everything.
pub fn still_open(payment: &Payment, amount: u64) -> u64 {
    // The old `_` arm accepted the new variant without a word. With all
    // variants listed, the next new one will be a compile error here too.
    let covered = match payment {
        Payment::Cash | Payment::Card { .. } | Payment::Transfer(_) => amount,
        // A voucher can be worth more than the amount. Without `min`, the
        // subtraction below would go under zero and crash.
        Payment::Voucher { worth, .. } => amount.min(*worth),
    };
    amount - covered
}
