use tuple_structs::{CustomerId, OrderId, cancel_all, cancel_message};

#[test]
fn one_message() {
    assert_eq!(
        cancel_message(CustomerId(7), OrderId(1001)),
        "Customer #7: your order #1001 was cancelled."
    );
}

#[test]
fn all_messages_go_to_the_same_customer() {
    assert_eq!(
        cancel_all(CustomerId(7), &[OrderId(1001), OrderId(1002)]),
        [
            "Customer #7: your order #1001 was cancelled.",
            "Customer #7: your order #1002 was cancelled.",
        ],
        "cancel_all for customer 7 with the orders 1001 and 1002"
    );
}

#[test]
fn nothing_to_cancel() {
    assert!(cancel_all(CustomerId(7), &[]).is_empty());
}
