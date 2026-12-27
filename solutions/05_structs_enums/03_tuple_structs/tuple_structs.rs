// tuple_structs: Two numbers that look the same (one possible solution)

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CustomerId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderId(pub u64);

/// The text of the mail that we send after a cancellation.
pub fn cancel_message(customer: CustomerId, order: OrderId) -> String {
    format!("Customer #{}: your order #{} was cancelled.", customer.0, order.0)
}

/// Cancels several orders of one customer. Returns one message for each.
pub fn cancel_all(customer: CustomerId, orders: &[OrderId]) -> Vec<String> {
    let mut messages = Vec::new();
    for &order in orders {
        // The two arguments were swapped here. With `u64` that compiled. Now
        // it is a "mismatched types" error, and it can't come back.
        messages.push(cancel_message(customer, order));
    }
    messages
}
