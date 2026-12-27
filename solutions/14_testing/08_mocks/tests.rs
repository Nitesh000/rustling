// mocks: Testing without the bank (one possible solution)

use mockall::predicate::eq;

use super::*;

fn order(cents: u64) -> Order {
    Order { customer: "ana".into(), product: "lamp".into(), cents }
}

/// A warehouse with a lamp. It fails the test if `release` is called.
fn warehouse_with_a_lamp() -> MockWarehouse {
    let mut warehouse = MockWarehouse::new();
    warehouse.expect_reserve().with(eq("lamp")).times(1).returning(|_| true);
    warehouse
}

/// Expects exactly one mail to ana about the lamp.
fn one_mail() -> MockMailer {
    let mut mailer = MockMailer::new();
    // Not the whole text: a new wording shouldn't break this test.
    mailer
        .expect_send()
        .withf(|customer, text| customer == "ana" && text.contains("lamp"))
        .times(1)
        .returning(|_, _| ());
    mailer
}

#[test]
fn success_charges_once_and_sends_one_mail() {
    let mut payments = MockPayments::new();
    payments.expect_charge().with(eq("ana"), eq(500)).times(1).returning(|_, _| true);

    let result = checkout(&order(500), &warehouse_with_a_lamp(), &payments, &one_mail());
    assert_eq!(result, Ok(()));
}

#[test]
fn sold_out_charges_nobody() {
    let mut warehouse = MockWarehouse::new();
    warehouse.expect_reserve().returning(|_| false);

    // Without expectations, these two fail the test on any call.
    let (payments, mailer) = (MockPayments::new(), MockMailer::new());
    let result = checkout(&order(500), &warehouse, &payments, &mailer);
    assert_eq!(result, Err(CheckoutError::SoldOut));
}

#[test]
fn a_declined_card_puts_the_product_back() {
    let mut warehouse = warehouse_with_a_lamp();
    warehouse.expect_release().with(eq("lamp")).times(1).returning(|_| ());
    let mut payments = MockPayments::new();
    payments.expect_charge().returning(|_, _| false);

    let result = checkout(&order(500), &warehouse, &payments, &MockMailer::new());
    assert_eq!(result, Err(CheckoutError::Declined));
}

#[test]
fn a_free_order_needs_no_bank() {
    let result = checkout(&order(0), &warehouse_with_a_lamp(), &MockPayments::new(), &one_mail());
    assert_eq!(result, Ok(()));
}
