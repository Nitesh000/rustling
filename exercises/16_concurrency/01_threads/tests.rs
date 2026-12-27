use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

use threads::count_words;

fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

#[test]
fn adds_up_all_pages() {
    let pages = vec!["one two".to_string(), String::new(), "three four five".to_string()];
    assert_eq!(count_words(pages, words), 5);
}

#[test]
fn no_pages_no_words() {
    assert_eq!(count_words(Vec::new(), words), 0);
}

#[test]
fn all_pages_are_counted_at_the_same_time() {
    static STARTED: Mutex<usize> = Mutex::new(0);
    static CHANGED: Condvar = Condvar::new();

    // Every count waits until all three have started. That can only work when
    // three threads run side by side.
    fn meet(text: &str) -> usize {
        let mut started = STARTED.lock().unwrap();
        *started += 1;
        CHANGED.notify_all();
        let (_started, wait) =
            CHANGED.wait_timeout_while(started, Duration::from_secs(2), |n| *n < 3).unwrap();
        if wait.timed_out() { 1000 } else { words(text) }
    }

    let pages = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert_eq!(
        count_words(pages, meet),
        3,
        "the threads ran one after the other. That is slower than using no threads at all"
    );
}

#[test]
fn the_work_happens_on_other_threads() {
    fn on_the_main_thread(_: &str) -> usize {
        // Test threads have the name of the test, spawned threads have none.
        usize::from(thread::current().name().is_some())
    }
    let pages = vec!["a".to_string(), "b".to_string()];
    assert_eq!(
        count_words(pages, on_the_main_thread),
        0,
        "a page was counted without a new thread"
    );
}
