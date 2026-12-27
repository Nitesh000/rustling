mod loom_check;

use bounded_queue::Queue;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[test]
fn first_in_first_out() {
    let queue = Queue::new(4);
    assert_eq!(queue.pop(), None);
    for n in 0..4 {
        assert_eq!(queue.push(n), Ok(()));
    }
    assert_eq!(queue.push(99), Err(99), "all 4 slots are full");
    assert_eq!(queue.pop(), Some(0));
    assert_eq!(queue.push(4), Ok(()), "one slot is free again");
    assert_eq!(queue.push(99), Err(99));
    let rest: Vec<i32> = std::iter::from_fn(|| queue.pop()).collect();
    assert_eq!(rest, [1, 2, 3, 4]);
}

#[test]
fn works_for_many_rounds() {
    let queue = Queue::new(3);
    assert_eq!(queue.capacity(), 4);
    for n in 0..1000 {
        queue.push(n).unwrap();
        queue.push(n + 1).unwrap();
        assert_eq!((queue.pop(), queue.pop()), (Some(n), Some(n + 1)));
        assert_eq!(queue.pop(), None);
    }
}

#[test]
fn values_that_nobody_took_are_dropped() {
    let value = Rc::new(());
    let queue = Queue::new(4);
    for _ in 0..3 {
        queue.push(value.clone()).unwrap();
    }
    drop(queue.pop());
    assert_eq!(Rc::strong_count(&value), 3, "pop hands the value over, exactly once");
    drop(queue);
    assert_eq!(Rc::strong_count(&value), 1, "the queue must drop what is left in it");
}

#[test]
fn many_producers_and_consumers() {
    const PER_THREAD: usize = 5000;
    let queue = Queue::new(8);
    let (taken, sum) = (AtomicUsize::new(0), AtomicUsize::new(0));
    // Check with one thread first, so that a mistake can't make this wait forever.
    assert!(queue.push(0).is_ok() && queue.pop() == Some(0));

    thread::scope(|scope| {
        for t in 0..3 {
            let queue = &queue;
            scope.spawn(move || {
                for n in 0..PER_THREAD {
                    let mut value = t * PER_THREAD + n;
                    while let Err(back) = queue.push(value) {
                        value = back;
                        thread::yield_now();
                    }
                }
            });
        }
        for _ in 0..3 {
            scope.spawn(|| {
                while taken.load(Ordering::Relaxed) < 3 * PER_THREAD {
                    match queue.pop() {
                        Some(value) => {
                            sum.fetch_add(value, Ordering::Relaxed);
                            taken.fetch_add(1, Ordering::Relaxed);
                        }
                        None => thread::yield_now(),
                    }
                }
            });
        }
    });
    let all = 3 * PER_THREAD;
    assert_eq!(taken.into_inner(), all);
    assert_eq!(sum.into_inner(), all * (all - 1) / 2, "a value got lost or came twice");
}

// From here on: the same source file, checked by loom.
mod sync {
    pub use loom::cell::UnsafeCell;
    pub use loom::sync::atomic::AtomicUsize;
}

#[path = "bounded_queue.rs"]
#[allow(dead_code)]
mod with_loom;

#[test]
fn loom_two_producers() {
    loom_check::check(|| {
        let queue = loom::sync::Arc::new(with_loom::Queue::new(2));
        let other = {
            let queue = queue.clone();
            loom::thread::spawn(move || queue.push(1).unwrap())
        };
        queue.push(2).unwrap();
        other.join().unwrap();
        let mut values = [queue.pop(), queue.pop()];
        values.sort();
        assert_eq!(values, [Some(1), Some(2)]);
    });
}

#[test]
fn loom_producer_and_consumer() {
    loom_check::check(|| {
        let queue = loom::sync::Arc::new(with_loom::Queue::new(2));
        queue.push(0).unwrap();
        queue.push(1).unwrap();
        let other = {
            let queue = queue.clone();
            loom::thread::spawn(move || queue.push(2).is_ok())
        };
        let mut values: Vec<i32> = [queue.pop(), queue.pop()].into_iter().flatten().collect();
        assert_eq!(values, [0, 1]);
        let pushed = other.join().unwrap();
        values.extend(queue.pop());
        assert_eq!(values.len(), 2 + usize::from(pushed));
    });
}
