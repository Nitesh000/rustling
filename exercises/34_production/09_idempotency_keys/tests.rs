use futures::future::join_all;
use idempotency_keys::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;
use tokio::time::{Instant, sleep, timeout};

/// Needs one second per charge. The first `failures` charges fail.
#[derive(Default)]
struct SlowBank {
    failures: AtomicUsize,
    charged: Mutex<Vec<u64>>,
}

impl Bank for &SlowBank {
    async fn charge(&self, cents: u64) -> Result<String, PayError> {
        sleep(Duration::from_secs(1)).await;
        if self.failures.load(SeqCst) > 0 {
            self.failures.fetch_sub(1, SeqCst);
            return Err(PayError::Bank("try later".into()));
        }
        let mut charged = self.charged.lock().unwrap();
        charged.push(cents);
        Ok(format!("receipt {}", charged.len()))
    }
}

impl SlowBank {
    fn charged(&self) -> Vec<u64> {
        self.charged.lock().unwrap().clone()
    }
}

#[tokio::test(start_paused = true)]
async fn a_repeated_request_gets_the_old_receipt() {
    let bank = SlowBank::default();
    let payments = Payments::new(&bank);
    let first = payments.pay("k1", 500).await;
    assert_eq!(first, Ok("receipt 1".into()));
    assert_eq!(payments.pay("k1", 500).await, first);
    assert_eq!(
        payments.pay("k2", 500).await,
        Ok("receipt 2".into()),
        "a new key is a new purchase"
    );
    assert_eq!(bank.charged(), [500, 500]);
}

#[tokio::test(start_paused = true)]
async fn impatient_clients_are_charged_once() {
    let bank = SlowBank::default();
    let payments = Payments::new(&bank);
    let attempts = (0..5).map(|n| {
        let payments = &payments;
        async move {
            sleep(Duration::from_millis(n * 10)).await;
            payments.pay("k1", 500).await
        }
    });
    let results = join_all(attempts).await;
    assert_eq!(
        bank.charged(),
        [500],
        "the same purchase was charged {} times",
        bank.charged().len()
    );
    assert!(
        results.iter().all(|r| *r == Ok("receipt 1".into())),
        "everybody gets the same receipt: {results:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn customers_do_not_wait_for_each_other() {
    let bank = SlowBank::default();
    let payments = Payments::new(&bank);
    let keys: Vec<_> = (0..20).map(|n| format!("customer {n}")).collect();
    let start = Instant::now();
    join_all(keys.iter().map(|k| payments.pay(k, 100))).await;
    assert_eq!(bank.charged().len(), 20);
    assert_eq!(
        start.elapsed(),
        Duration::from_secs(1),
        "different keys must be paid at the same time"
    );
}

#[tokio::test(start_paused = true)]
async fn a_failure_is_not_remembered() {
    let bank = SlowBank {
        failures: AtomicUsize::new(1),
        ..Default::default()
    };
    let payments = Payments::new(&bank);
    assert_eq!(
        payments.pay("k1", 500).await,
        Err(PayError::Bank("try later".into()))
    );
    assert_eq!(
        payments.pay("k1", 500).await,
        Ok("receipt 1".into()),
        "the customer must be able to try again"
    );
    assert_eq!(bank.charged(), [500]);
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_request_does_not_block_the_key() {
    let bank = SlowBank::default();
    let payments = Payments::new(&bank);
    let gone = timeout(Duration::from_millis(100), payments.pay("k1", 500)).await;
    assert!(gone.is_err(), "the client hung up");
    let second = timeout(Duration::from_secs(60), payments.pay("k1", 500)).await;
    assert_eq!(
        second,
        Ok(Ok("receipt 1".into())),
        "the key is stuck after the first request was dropped"
    );
}

#[tokio::test(start_paused = true)]
async fn a_key_belongs_to_one_amount() {
    let bank = SlowBank::default();
    let payments = Payments::new(&bank);
    let (a, b) = tokio::join!(payments.pay("k1", 500), payments.pay("k1", 900));
    assert_eq!(
        (a, b),
        (Ok("receipt 1".into()), Err(PayError::KeyReused)),
        "also while the first one is running"
    );
    assert_eq!(
        payments.pay("k1", 900).await,
        Err(PayError::KeyReused),
        "an old receipt for another purchase hides a bug in the app"
    );
    assert_eq!(bank.charged(), [500]);
}
