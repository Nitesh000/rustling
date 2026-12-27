use visibility::{Account, audit};

#[test]
fn users_can_deposit_and_read_the_balance() {
    let mut account = Account::new();
    account.deposit(700);
    account.deposit(300);
    assert_eq!(account.balance(), 1000);
}

#[test]
fn nobody_withdraws_more_than_there_is() {
    let mut account = Account::new();
    account.deposit(500);
    assert!(!account.withdraw(501));
    assert_eq!(account.balance(), 500, "a refused withdrawal changes nothing");
    assert!(account.withdraw(500));
    assert_eq!(account.balance(), 0);
}

#[test]
fn the_audit_can_see_the_history() {
    let mut account = Account::new();
    account.deposit(500);
    account.withdraw(200);
    assert!(audit::is_consistent(&account));
}
