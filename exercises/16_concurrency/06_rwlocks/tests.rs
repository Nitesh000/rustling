use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

use rwlocks::PageCache;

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

const HANG: &str = "`write` waits until all readers are gone. How long does the guard from `read` \
    live?";

#[test]
fn loads_a_new_page() {
    let page = in_time(|| PageCache::new().get_or_load("/home", || "Welcome".into()), HANG);
    assert_eq!(&*page, "Welcome");
}

#[test]
fn a_known_page_is_not_loaded_again() {
    let page = in_time(
        || {
            let cache = PageCache::new();
            cache.get_or_load("/home", || "old".into());
            cache.get_or_load("/home", || panic!("loaded a page that was in the cache"))
        },
        HANG,
    );
    assert_eq!(&*page, "old");
}

#[test]
fn pages_dont_get_mixed_up() {
    in_time(
        || {
            let cache = PageCache::new();
            assert_eq!(&*cache.get_or_load("/a", || "A".into()), "A");
            assert_eq!(&*cache.get_or_load("/b", || "B".into()), "B");
            assert_eq!(&*cache.get_or_load("/a", || "?".into()), "A");
        },
        HANG,
    );
}

#[test]
fn the_same_new_page_is_loaded_once() {
    let loads = in_time(
        || {
            let cache = PageCache::new();
            let (loads, start) = (AtomicUsize::new(0), Barrier::new(8));
            let pages: Vec<Arc<str>> = thread::scope(|s| {
                let workers: Vec<_> = (0..8)
                    .map(|_| {
                        s.spawn(|| {
                            start.wait();
                            cache.get_or_load("/news", || {
                                loads.fetch_add(1, Ordering::Relaxed);
                                thread::sleep(Duration::from_millis(50));
                                "News".into()
                            })
                        })
                    })
                    .collect();
                workers.into_iter().map(|w| w.join().unwrap()).collect()
            });
            assert!(pages.iter().all(|p| &**p == "News"));
            loads.load(Ordering::Relaxed)
        },
        HANG,
    );
    assert_eq!(
        loads, 1,
        "several threads found nothing and all loaded the page. Check again under the write lock"
    );
}
