use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

use mutexes::{BuyError, TicketOffice};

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

const HANG: &str = "is the lock still held while `pay` runs? Nobody else can use the office then";

#[test]
fn simple_sales() {
    let office = TicketOffice::new(3);
    assert_eq!(office.buy(2, || true), Ok(()));
    assert_eq!(office.left(), 1);
    assert_eq!(office.buy(1, || true), Ok(()));
    assert_eq!(office.left(), 0);
}

#[test]
fn nobody_pays_for_a_sold_out_show() {
    let office = TicketOffice::new(1);
    let result = office.buy(2, || panic!("asked for money although there are too few tickets"));
    assert_eq!(result, Err(BuyError::SoldOut));
    assert_eq!(office.left(), 1);
}

#[test]
fn a_failed_payment_gives_the_tickets_back() {
    let office = TicketOffice::new(5);
    assert_eq!(office.buy(2, || false), Err(BuyError::PaymentFailed));
    assert_eq!(office.left(), 5, "the payment failed, so the tickets are for sale again");
}

#[test]
fn the_last_ticket_is_sold_once() {
    let (first, second) = in_time(
        || {
            let office = TicketOffice::new(1);
            let mut second = None;
            // While Ada is paying, Ben tries to buy the same ticket.
            let first = office.buy(1, || {
                second = Some(office.buy(1, || true));
                true
            });
            (first, second.expect("`pay` was not called"))
        },
        HANG,
    );
    assert_eq!(first, Ok(()), "Ada came first");
    assert_eq!(second, Err(BuyError::SoldOut), "Ben bought the ticket that Ada was paying for");
}

#[test]
fn others_can_buy_while_somebody_pays() {
    let left = in_time(
        || {
            let office = TicketOffice::new(10);
            office.buy(3, || office.buy(4, || true).is_ok()).unwrap();
            office.left()
        },
        HANG,
    );
    assert_eq!(left, 3);
}

#[test]
fn a_crowd_buys_exactly_what_is_there() {
    let sold = in_time(
        || {
            let office = Arc::new(TicketOffice::new(50));
            let sold = Arc::new(AtomicU32::new(0));
            let start = Arc::new(Barrier::new(8));
            let buyers: Vec<_> = (0..8)
                .map(|_| {
                    let (office, sold, start) = (office.clone(), sold.clone(), start.clone());
                    thread::spawn(move || {
                        start.wait();
                        for _ in 0..20 {
                            if office.buy(1, || true).is_ok() {
                                sold.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                    })
                })
                .collect();
            buyers.into_iter().for_each(|b| b.join().unwrap());
            sold.load(Ordering::Relaxed)
        },
        HANG,
    );
    assert_eq!(sold, 50, "there were 50 tickets");
}
