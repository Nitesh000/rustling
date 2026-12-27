// mocks: Testing without the bank
//
// You can't charge a real card in every test. If the code only knows a trait,
// a test can pass in a stand-in. The crate `mockall` writes stand-ins, called
// mocks, and they also check how they are used:
//
//     let mut payments = MockPayments::new();
//     payments.expect_charge()
//         .withf(|customer, cents| customer == "ana" && *cents == 500)
//         .times(1)
//         .returning(|_, _| true);
//
// The test fails if `charge` is called with other values, too often, or not at
// all. A mock without expectations fails on ANY call. That is how you say "this
// must not happen".
//
// Mock only the borders of your system, such as banks, mail and clocks. A test
// that mocks everything only repeats the code.
//
// YOUR TASK: `checkout` in mocks.rs is correct. Read its description, then
// write tests that catch every broken version.
//
// Check it:  cargo run -- check mocks
// Stuck?     cargo run -- hint mocks

use super::*;

fn order(cents: u64) -> Order {
    Order { customer: "ana".into(), product: "lamp".into(), cents }
}

#[test]
fn a_successful_checkout() {
    let mut warehouse = MockWarehouse::new();
    warehouse.expect_reserve().returning(|_| true);
    let mut payments = MockPayments::new();
    payments.expect_charge().returning(|_, _| true);
    let mut mailer = MockMailer::new();
    mailer.expect_send().returning(|_, _| ());

    assert_eq!(checkout(&order(500), &warehouse, &payments, &mailer), Ok(()));
}

// TODO: be more exact above, and test the other ways through `checkout`
