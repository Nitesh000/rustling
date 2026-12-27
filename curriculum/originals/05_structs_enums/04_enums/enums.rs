// enums: A new way to pay
//
// An enum value is exactly one of several variants. Each variant can carry its
// own data:
//
//     enum Shape {
//         Dot,                                 // nothing
//         Circle(u32),                         // one value
//         Rect { width: u32, height: u32 },    // named fields
//     }
//
//     match shape {
//         Shape::Dot => 0,
//         Shape::Circle(radius) => radius * 2,
//         Shape::Rect { width, .. } => width,
//     }
//
// `match` must cover every variant. So when an enum grows, the compiler shows
// you all the places that have to change. An arm `_ => ...` turns that off.
//
// YOUR TASK: our shop now accepts vouchers. Add the variant
//
//     Voucher { code: String, worth: u64 }    // worth in cents
//
// to `Payment`, and make every function handle it as its comment says.
//
// Check it:  cargo run -- check enums
// Stuck?     cargo run -- hint enums

#[derive(Debug)]
pub enum Payment {
    Cash,
    Card { last_digits: String },
    Transfer(String),
}

/// The line on the receipt: "cash", "card ending in 1234",
/// "transfer from <account>" or "voucher <code>".
pub fn receipt_line(payment: &Payment) -> String {
    match payment {
        Payment::Cash => "cash".to_string(),
        Payment::Card { last_digits } => format!("card ending in {last_digits}"),
        Payment::Transfer(account) => format!("transfer from {account}"),
    }
}

/// What the payment costs us, in cents. Cards cost 1 percent, rounded down.
/// Everything else is free.
pub fn fee(payment: &Payment, amount: u64) -> u64 {
    match payment {
        Payment::Card { .. } => amount / 100,
        Payment::Cash | Payment::Transfer(_) => 0,
    }
}

/// What the customer still has to pay after this payment, in cents. A voucher
/// covers only what it is worth. All other payments cover everything.
pub fn still_open(payment: &Payment, amount: u64) -> u64 {
    let covered = match payment {
        _ => amount,
    };
    amount - covered
}
