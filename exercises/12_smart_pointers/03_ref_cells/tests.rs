use ref_cells::{NotEnoughMoney, Rates, open_account, transfer};
use std::rc::Rc;

#[test]
fn money_moves_between_two_accounts() {
    let (ada, bob) = (open_account(100), open_account(5));
    assert_eq!(transfer(&ada, &bob, 30), Ok(()));
    assert_eq!(ada.borrow().cents, 70);
    assert_eq!(bob.borrow().cents, 35);
}

#[test]
fn a_refused_transfer_changes_nothing() {
    let (ada, bob) = (open_account(100), open_account(5));
    assert_eq!(transfer(&ada, &bob, 101), Err(NotEnoughMoney));
    assert_eq!(ada.borrow().cents, 100);
    assert_eq!(bob.borrow().cents, 5);
}

#[test]
fn a_transfer_to_the_same_account_is_harmless() {
    let ada = open_account(100);
    let same = Rc::clone(&ada);
    assert_eq!(transfer(&ada, &same, 30), Ok(()));
    assert_eq!(ada.borrow().cents, 100, "the money comes from this account and goes to this account");
    assert_eq!(transfer(&ada, &same, 101), Err(NotEnoughMoney));
    assert_eq!(ada.borrow().cents, 100);
}

#[test]
fn nothing_stays_borrowed_after_a_transfer() {
    let (ada, bob) = (open_account(100), open_account(5));
    transfer(&ada, &bob, 1).unwrap();
    assert!(ada.try_borrow_mut().is_ok());
    assert!(bob.try_borrow_mut().is_ok());
}

#[test]
fn a_new_currency_can_be_asked_for() {
    let rates = Rates::default();
    assert_eq!(rates.rate("EUR"), 236);
}

#[test]
fn every_currency_is_asked_for_only_once() {
    let rates = Rates::default();
    let first = rates.rate("EUR");
    assert_eq!(rates.rate("EUR"), first);
    assert_eq!(rates.questions(), 1, "the second answer must come from memory");
    rates.rate("CHF");
    assert_eq!(rates.questions(), 2);
}
