use std::collections::HashSet;
use std::sync::Barrier;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use atomics::Uploads;

const THREADS: usize = 8;
const ROUNDS: usize = 20_000;

#[test]
fn numbers_start_at_one() {
    let uploads = Uploads::new(10);
    assert_eq!(uploads.start(), Some(1), "`fetch_add` returns the value from before");
    assert_eq!(uploads.start(), Some(2));
    assert_eq!(uploads.start(), Some(3));
}

#[test]
fn the_limit_is_respected() {
    let uploads = Uploads::new(2);
    assert_eq!(uploads.start(), Some(1));
    assert_eq!(uploads.start(), Some(2));
    assert_eq!(uploads.start(), None, "two are active, and two is the limit");
    assert_eq!(uploads.start(), None);
    uploads.finish(10);
    assert_eq!(uploads.start(), Some(3), "a refused upload must not use up a number or a place");
    assert_eq!(uploads.start(), None);
}

#[test]
fn a_limit_of_zero_allows_nothing() {
    assert_eq!(Uploads::new(0).start(), None);
}

#[test]
fn remembers_the_largest() {
    let uploads = Uploads::new(5);
    assert_eq!(uploads.largest(), 0);
    for bytes in [30, 500, 20] {
        uploads.start();
        uploads.finish(bytes);
    }
    assert_eq!(uploads.largest(), 500);
}

#[test]
fn no_number_is_given_twice() {
    let uploads = Uploads::new(THREADS);
    let start = Barrier::new(THREADS);
    let ids: Vec<u64> = thread::scope(|s| {
        let workers: Vec<_> = (0..THREADS)
            .map(|_| {
                s.spawn(|| {
                    start.wait();
                    (0..ROUNDS)
                        .map(|_| {
                            // There is a place for every thread, so this never fails.
                            let id = uploads.start().expect("there was a free place");
                            uploads.finish(id);
                            id
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    let different: HashSet<_> = ids.iter().collect();
    assert_eq!(different.len(), THREADS * ROUNDS, "two uploads got the same number");
    assert_eq!(uploads.largest(), (THREADS * ROUNDS) as u64, "a new record was overwritten");
}

#[test]
fn a_crowd_never_exceeds_the_limit() {
    const LIMIT: usize = 3;
    let uploads = Uploads::new(LIMIT);
    let inside = AtomicUsize::new(0);
    let most = AtomicUsize::new(0);
    let start = Barrier::new(THREADS);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                start.wait();
                for _ in 0..ROUNDS {
                    if uploads.start().is_some() {
                        most.fetch_max(inside.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                        inside.fetch_sub(1, Ordering::SeqCst);
                        uploads.finish(1);
                    }
                }
            });
        }
    });
    let most = most.into_inner();
    assert!(most <= LIMIT, "{most} uploads were active at once, the limit is {LIMIT}");
    // If an update was lost, the count of active uploads is wrong now.
    let free = (0..THREADS).filter(|_| uploads.start().is_some()).count();
    assert_eq!(free, LIMIT, "all uploads are finished, so all {LIMIT} places must be free");
}
