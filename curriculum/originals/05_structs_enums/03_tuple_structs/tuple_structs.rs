// tuple_structs: Two numbers that look the same
//
// A tuple struct has a name, but its fields have none:
//
//     struct Meters(f64);
//
//     let m = Meters(3.5);
//     m.0                     // 3.5
//     let Meters(inner) = m;  // takes it apart
//
// With one field it is called a "newtype". It costs nothing when the program
// runs, and it gives a plain number a meaning that the compiler can check.
//
// This shop has a problem. Both kinds of id are a `u64`, and customers get
// strange messages. Nobody has found out why.
//
// YOUR TASK: let `cancel_message` and `cancel_all` take `CustomerId` and
// `OrderId` instead of `u64`. Then follow the compiler until it is happy.
//
// Check it:  cargo run -- check tuple_structs
// Stuck?     cargo run -- hint tuple_structs

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CustomerId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderId(pub u64);

/// The text of the mail that we send after a cancellation.
pub fn cancel_message(customer: u64, order: u64) -> String {
    format!("Customer #{customer}: your order #{order} was cancelled.")
}

/// Cancels several orders of one customer. Returns one message for each.
pub fn cancel_all(customer: u64, orders: &[u64]) -> Vec<String> {
    let mut messages = Vec::new();
    for &order in orders {
        messages.push(cancel_message(order, customer));
    }
    messages
}
