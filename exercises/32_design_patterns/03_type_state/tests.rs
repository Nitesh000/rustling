use type_state::Payment;

#[test]
fn a_payment_from_start_to_end() {
    let payment = Payment::new(1999);
    assert_eq!(payment.cents(), 1999);
    let payment = payment.authorize("bank-7");
    assert_eq!((payment.cents(), payment.bank_code()), (1999, "bank-7"));
    let payment = payment.capture(42);
    assert_eq!((payment.cents(), payment.receipt()), (1999, 42));
}

#[test]
fn a_cancelled_payment_can_start_again() {
    let payment = Payment::new(500).authorize("bank-1").cancel().authorize("bank-2");
    assert_eq!((payment.cents(), payment.bank_code()), (500, "bank-2"));
}
