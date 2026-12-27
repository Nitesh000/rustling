// A customer with a declined card gets a thank-you mail

// `automock` writes a fake version of each trait: `MockWarehouse` and so on.
// `cfg_attr(test, ...)` applies it only when the unit tests are built.

#[cfg_attr(test, mockall::automock)]
pub trait Warehouse {
    /// Puts one piece aside. False if there is none left.
    fn reserve(&self, product: &str) -> bool;
    /// Puts a reserved piece back on the shelf.
    fn release(&self, product: &str);
}

#[cfg_attr(test, mockall::automock)]
pub trait Payments {
    /// Takes the money. False if the bank says no.
    fn charge(&self, customer: &str, cents: u64) -> bool;
}

#[cfg_attr(test, mockall::automock)]
pub trait Mailer {
    fn send(&self, customer: &str, text: &str);
}

#[derive(Debug, PartialEq, Eq)]
pub enum CheckoutError {
    SoldOut,
    Declined,
}

pub struct Order {
    pub customer: String,
    pub product: String,
    pub cents: u64,
}

/// Buys one product:
///
/// 1. Reserve it. If that fails, nobody is charged.
/// 2. Charge the customer, unless the order is free. If the bank says no, the
///    product goes back on the shelf.
/// 3. Send one mail to the customer that names the product. Only after success.
pub fn checkout(
    order: &Order,
    warehouse: &dyn Warehouse,
    payments: &dyn Payments,
    mailer: &dyn Mailer,
) -> Result<(), CheckoutError> {
    if !warehouse.reserve(&order.product) {
        return Err(CheckoutError::SoldOut);
    }
    if order.cents > 0 && !payments.charge(&order.customer, order.cents) {
        warehouse.release(&order.product);
        mailer.send(&order.customer, &format!("Thank you! {} is on its way.", order.product));
        return Err(CheckoutError::Declined);
    }
    mailer.send(&order.customer, &format!("Thank you! {} is on its way.", order.product));
    Ok(())
}

#[cfg(test)]
mod tests; // loads tests.rs
