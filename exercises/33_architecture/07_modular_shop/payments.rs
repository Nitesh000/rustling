// The port to the payment provider. You don't need to edit this.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaymentId(pub u32);

#[derive(Debug, PartialEq)]
pub struct Declined;

pub trait Payments {
    fn charge(&mut self, customer: &str, cents: u64) -> Result<PaymentId, Declined>;
    fn refund(&mut self, payment: PaymentId);
}
