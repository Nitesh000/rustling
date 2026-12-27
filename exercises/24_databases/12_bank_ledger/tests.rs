use std::path::PathBuf;
use std::thread;

use bank_ledger::{Ledger, LedgerError};
use tempfile::TempDir;

/// Ada has 100.00, Bo has nothing. `world` is where money comes from.
fn bank() -> (TempDir, PathBuf, Ledger) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bank.db");
    let mut ledger = Ledger::open(&path).unwrap();
    ledger.add_account("world", true).unwrap();
    ledger.add_account("ada", false).unwrap();
    ledger.add_account("bo", false).unwrap();
    ledger.transfer("start", "world", "ada", 100_00).unwrap();
    (dir, path, ledger)
}

fn balances(l: &Ledger) -> (i64, i64) {
    (l.balance("ada").unwrap(), l.balance("bo").unwrap())
}

#[test]
fn money_moves() {
    let (_dir, _, mut l) = bank();
    assert_eq!(balances(&l), (100_00, 0));
    l.transfer("rent", "ada", "bo", 30_00).unwrap();
    assert_eq!(balances(&l), (70_00, 30_00));
    assert_eq!(l.balance("world"), Ok(-100_00), "the sum of all accounts is 0");
}

#[test]
fn all_money_can_be_spent_but_no_more() {
    let (_dir, _, mut l) = bank();
    assert_eq!(l.transfer("a", "ada", "bo", 100_01), Err(LedgerError::InsufficientFunds { available: 100_00 }));
    assert_eq!(balances(&l), (100_00, 0));
    l.transfer("b", "ada", "bo", 100_00).unwrap();
    assert_eq!(balances(&l), (0, 100_00));
}

#[test]
fn strange_transfers_are_refused() {
    let (_dir, _, mut l) = bank();
    assert_eq!(l.transfer("a", "ada", "bo", 0), Err(LedgerError::InvalidAmount));
    assert_eq!(l.transfer("a", "bo", "ada", -50_00), Err(LedgerError::InvalidAmount), "this would steal from Ada");
    assert_eq!(l.transfer("a", "ada", "ada", 1), Err(LedgerError::SameAccount));
    assert_eq!(l.transfer("a", "ada", "eve", 1), Err(LedgerError::UnknownAccount("eve".into())));
    assert_eq!(l.transfer("a", "eve", "ada", 1), Err(LedgerError::UnknownAccount("eve".into())));
    assert_eq!(l.balance("eve"), Err(LedgerError::UnknownAccount("eve".into())));
    assert_eq!(balances(&l), (100_00, 0));
}

#[test]
fn a_repeated_request_moves_money_once() {
    let (_dir, _, mut l) = bank();
    let first = l.transfer("pay-1", "ada", "bo", 60_00).unwrap();
    let again = l.transfer("pay-1", "ada", "bo", 60_00);
    assert_eq!(again, Ok(first), "a repeated request gets the first answer, even if the money is gone by now");
    assert_eq!(balances(&l), (40_00, 60_00));
}

#[test]
fn a_key_belongs_to_one_transfer() {
    let (_dir, _, mut l) = bank();
    l.transfer("pay-1", "ada", "bo", 10_00).unwrap();
    assert_eq!(l.transfer("pay-1", "ada", "bo", 20_00), Err(LedgerError::KeyReused));
    assert_eq!(l.transfer("pay-1", "bo", "ada", 10_00), Err(LedgerError::KeyReused));
    assert_eq!(balances(&l), (90_00, 10_00));
}

#[test]
fn a_failed_transfer_does_not_use_up_its_key() {
    let (_dir, _, mut l) = bank();
    l.transfer("pay-1", "ada", "bo", 500_00).unwrap_err();
    l.transfer("more", "world", "ada", 400_00).unwrap();
    l.transfer("pay-1", "ada", "bo", 500_00).expect("now there is enough money");
    assert_eq!(balances(&l), (0, 500_00));
}

#[test]
fn statements_show_the_running_balance() {
    let (_dir, _, mut l) = bank();
    l.transfer("rent", "ada", "bo", 30_00).unwrap();
    l.transfer("refund", "bo", "ada", 5_00).unwrap();
    let expected = [("start", 100_00, 100_00), ("rent", -30_00, 70_00), ("refund", 5_00, 75_00)];
    let got = l.statement("ada").unwrap();
    let got: Vec<_> = got.iter().map(|(k, c, b)| (k.as_str(), *c, *b)).collect();
    assert_eq!(got, expected);
}

#[test]
fn the_ledger_survives_a_restart() {
    let (_dir, path, mut l) = bank();
    l.transfer("rent", "ada", "bo", 1).unwrap();
    drop(l);
    assert_eq!(balances(&Ledger::open(&path).unwrap()), (99_99, 1));
}

#[test]
fn threads_can_not_spend_the_same_money() {
    let (_dir, path, l) = bank();
    let workers: Vec<_> = (0..4)
        .map(|w| {
            let path = path.clone();
            thread::spawn(move || {
                let mut l = Ledger::open(&path).unwrap();
                let pay = |i| match l.transfer(&format!("{w}-{i}"), "ada", "bo", 15_00) {
                    Ok(_) => true,
                    Err(LedgerError::InsufficientFunds { .. }) => false,
                    Err(e) => panic!("transfers that overlap must wait for each other: {e:?}"),
                };
                (0..4).map(pay).filter(|&ok| ok).count()
            })
        })
        .collect();
    let paid: usize = workers.into_iter().map(|w| w.join().unwrap()).sum();
    assert_eq!(paid, 6, "100.00 is enough for six payments of 15.00");
    assert_eq!(balances(&l), (10_00, 90_00));
}
