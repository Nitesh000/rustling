use std::error::Error;

use custom_errors::{Account, WithdrawError};

fn account(balance: u64) -> Account {
    Account { balance, frozen: false, daily_limit: 50_000 }
}

#[test]
fn takes_money_out() {
    let mut a = account(1_000);
    assert_eq!(a.withdraw(300), Ok(700));
    assert_eq!(a.withdraw(700), Ok(0), "taking everything is allowed");
    assert_eq!(a.balance, 0);
}

#[test]
fn not_enough_money() {
    let mut a = account(1_000);
    assert_eq!(a.withdraw(1_250), Err(WithdrawError::NotEnough { missing: 250 }));
    assert_eq!(a.balance, 1_000, "after an error the balance must be the same as before");
}

#[test]
fn over_the_limit() {
    let mut a = account(90_000);
    assert_eq!(a.withdraw(50_001), Err(WithdrawError::OverLimit { limit: 50_000 }));
    assert_eq!(a.balance, 90_000);
    assert_eq!(a.withdraw(50_000), Ok(40_000), "exactly the limit is allowed");
}

#[test]
fn the_first_problem_wins() {
    let mut a = Account { balance: 10, frozen: true, daily_limit: 100 };
    assert_eq!(a.withdraw(1_000), Err(WithdrawError::Frozen));
    a.frozen = false;
    assert_eq!(a.withdraw(1_000), Err(WithdrawError::OverLimit { limit: 100 }));
}

#[test]
fn messages_for_people() {
    assert_eq!(WithdrawError::Frozen.to_string(), "account is frozen");
    assert_eq!(WithdrawError::OverLimit { limit: 50_000 }.to_string(), "daily limit is 50000 cents");
    assert_eq!(
        WithdrawError::NotEnough { missing: 250 }.to_string(),
        "not enough money: 250 cents are missing"
    );
}

#[test]
fn it_is_a_real_error() {
    // Compiles only if WithdrawError implements the trait `Error`.
    let error: Box<dyn Error> = Box::new(WithdrawError::Frozen);
    assert_eq!(error.to_string(), "account is frozen");
}
