use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use deadlocks::{Account, TransferError, transfer};

/// Runs `work` on a thread of its own, so that a hang fails the test instead of
/// freezing it.
fn in_time<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, why: &str) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || tx.send(work()));
    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => panic!("still not finished after 3 seconds: {why}"),
        Err(RecvTimeoutError::Disconnected) => panic!("the code panicked, see the message above"),
    }
}

fn yes(_: u64) -> bool {
    true
}

#[test]
fn moves_the_money() {
    in_time(
        || {
            for (a, b) in [(1, 2), (2, 1)] {
                let (ada, ben) = (Account::new(a, 100), Account::new(b, 20));
                assert_eq!(transfer(&ada, &ben, 30, yes), Ok(()));
                assert_eq!((ada.balance(), ben.balance()), (70, 50));
                assert_eq!(transfer(&ada, &ben, 70, yes), Ok(()));
                assert_eq!((ada.balance(), ben.balance()), (0, 120));
            }
        },
        "one transfer alone must not block",
    );
}

#[test]
fn a_refused_transfer_changes_nothing() {
    in_time(
        || {
            for (a, b) in [(1, 2), (2, 1)] {
                let (ada, ben) = (Account::new(a, 100), Account::new(b, 20));
                assert_eq!(transfer(&ada, &ben, 101, yes), Err(TransferError::NotEnoughMoney));
                assert_eq!(transfer(&ada, &ben, 50, |n| n < 50), Err(TransferError::NotApproved));
                assert_eq!((ada.balance(), ben.balance()), (100, 20));
            }
        },
        "one transfer alone must not block",
    );
}

#[test]
fn a_transfer_to_the_same_account() {
    let (ok, too_much, balance) = in_time(
        || {
            let ada = Account::new(1, 100);
            (transfer(&ada, &ada, 40, yes), transfer(&ada, &ada, 400, yes), ada.balance())
        },
        "a thread that locks a mutex it already holds waits for itself",
    );
    assert_eq!(ok, Ok(()));
    assert_eq!(too_much, Err(TransferError::NotEnoughMoney));
    assert_eq!(balance, 100, "sending money to yourself makes nobody richer or poorer");
}

/// Two transfers in opposite directions. `approve` holds each of them up until
/// the other one has come equally far, or for 200 ms if that never happens.
#[test]
fn opposite_transfers_dont_block_each_other() {
    let balances = in_time(
        || {
            let ada = Arc::new(Account::new(1, 100));
            let ben = Arc::new(Account::new(2, 100));
            let gate = Arc::new((Mutex::new(0), Condvar::new()));
            let start = |from: &Arc<Account>, to: &Arc<Account>, amount| {
                let (from, to, gate) = (from.clone(), to.clone(), gate.clone());
                thread::spawn(move || {
                    transfer(&from, &to, amount, |_| {
                        let (arrived, changed) = &*gate;
                        let mut n = arrived.lock().unwrap();
                        *n += 1;
                        changed.notify_all();
                        let limit = Duration::from_millis(200);
                        drop(changed.wait_timeout_while(n, limit, |n| *n < 2).unwrap());
                        true
                    })
                })
            };
            let first = start(&ada, &ben, 10);
            let second = start(&ben, &ada, 30);
            assert_eq!(first.join().unwrap(), Ok(()));
            assert_eq!(second.join().unwrap(), Ok(()));
            (ada.balance(), ben.balance())
        },
        "deadlock! One thread has locked Ada and waits for Ben, the other has locked Ben and \
         waits for Ada",
    );
    assert_eq!(balances, (120, 80));
}

#[test]
fn no_money_appears_or_disappears() {
    let total = in_time(
        || {
            let accounts: Vec<_> = (0..4).map(|n| Account::new(n, 1000)).collect();
            let accounts = &accounts;
            thread::scope(|s| {
                for t in 0..4usize {
                    s.spawn(move || {
                        for i in 0..2000usize {
                            let (from, to) = ((t + i) % 4, (t * 3 + i * 7 + 1) % 4);
                            let _ = transfer(&accounts[from], &accounts[to], 7, yes);
                        }
                    });
                }
            });
            accounts.iter().map(Account::balance).sum::<u64>()
        },
        "many transfers at once ended in a deadlock",
    );
    assert_eq!(total, 4000);
}
