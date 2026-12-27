// `crate::order::Order` works too. `super` keeps working if `order` moves.
use super::Order;

/// Orders of 30.00 or more get 10 percent off.
pub fn for_order(order: &Order) -> u32 {
    let subtotal = order.subtotal();
    if subtotal >= 3000 { subtotal / 10 } else { 0 }
}
