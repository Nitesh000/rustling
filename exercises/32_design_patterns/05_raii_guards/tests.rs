use raii_guards::{Accounts, Pool, Transaction, transfer};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
fn a_worker_is_busy_during_the_job() {
    let pool = Pool::default();
    let inside = pool.run(|| {
        let nested = pool.run(|| Ok::<_, ()>(pool.busy())).unwrap();
        Ok::<_, ()>((pool.busy(), nested))
    });
    assert_eq!(inside, Ok((1, 2)), "busy during the job. If this is 0, the guard lived too short");
    assert_eq!(pool.busy(), 0);
}

#[test]
fn a_failed_job_ends_too() {
    let pool = Pool::default();
    assert_eq!(pool.run(|| Err::<(), _>("disk full")), Err("disk full"));
    assert_eq!(pool.busy(), 0, "the job is over, even if it failed");
}

#[test]
fn a_job_that_panics_ends_too() {
    let pool = Pool::default();
    let result = catch_unwind(AssertUnwindSafe(|| pool.run(|| -> Result<(), ()> { panic!("this panic is part of the test") })));
    assert!(result.is_err());
    assert_eq!(pool.busy(), 0, "a panic must not leave the worker busy forever");
}

fn accounts() -> Accounts {
    Accounts::from([("ada".to_string(), 100), ("bob".to_string(), 5)])
}

#[test]
fn a_transfer_moves_money() {
    let mut accounts = accounts();
    assert_eq!(transfer(&mut accounts, "ada", "bob", 30), Ok(()));
    assert_eq!(accounts, Accounts::from([("ada".to_string(), 70), ("bob".to_string(), 35)]));
}

#[test]
fn a_failed_transfer_changes_nothing() {
    let mut accounts = accounts();
    assert!(transfer(&mut accounts, "bob", "ada", 30).is_err());
    assert!(transfer(&mut accounts, "ada", "eve", 30).is_err());
    assert_eq!(accounts, self::accounts(), "the money must be back where it was");
}

#[test]
fn undo_restores_the_first_value() {
    let mut accounts = accounts();
    let mut tx = Transaction::begin(&mut accounts);
    tx.set("ada", 1);
    tx.set("ada", 2);
    tx.set("new", 3);
    tx.set("new", 4);
    assert_eq!(tx.balance("ada"), Some(2), "inside of the transaction the changes are visible");
    drop(tx);
    assert_eq!(accounts, self::accounts(), "ada had 100 before the transaction, and `new` didn't exist");
}

#[test]
fn a_panic_undoes_the_changes() {
    let mut accounts = accounts();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut tx = Transaction::begin(&mut accounts);
        tx.set("ada", 0);
        panic!("this panic is part of the test");
    }));
    assert!(result.is_err());
    assert_eq!(accounts, self::accounts());
}

#[test]
fn commit_keeps_the_changes() {
    let mut accounts = accounts();
    let mut tx = Transaction::begin(&mut accounts);
    tx.set("eve", 9);
    tx.commit();
    assert_eq!(accounts["eve"], 9);
}
