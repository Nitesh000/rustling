use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use scoped_threads::update_in_parts;

/// The sizes of the parts, largest first.
fn part_sizes(items: usize, workers: usize) -> Vec<usize> {
    let sizes = Mutex::new(Vec::new());
    update_in_parts(&mut vec![0u8; items], workers, |part| sizes.lock().unwrap().push(part.len()));
    let mut sizes = sizes.into_inner().unwrap();
    sizes.sort_by(|a, b| b.cmp(a));
    sizes
}

#[test]
fn every_item_is_updated_once() {
    for workers in 1..=12 {
        let mut pixels: Vec<u32> = (0..10).collect();
        update_in_parts(&mut pixels, workers, |part| part.iter_mut().for_each(|p| *p += 100));
        assert_eq!(pixels, (100..110).collect::<Vec<_>>(), "with {workers} workers");
    }
}

#[test]
fn never_more_parts_than_workers() {
    for (items, workers) in [(10, 3), (7, 4), (100, 7), (8, 8)] {
        let sizes = part_sizes(items, workers);
        assert!(
            sizes.len() <= workers,
            "{items} items for {workers} workers became {} parts: {sizes:?}. Which way do you round?",
            sizes.len()
        );
        assert_eq!(
            sizes[0],
            items.div_ceil(workers),
            "{items} items, {workers} workers: {sizes:?}"
        );
    }
}

#[test]
fn more_workers_than_items() {
    assert_eq!(part_sizes(2, 8), [1, 1], "nobody should get an empty part");
}

#[test]
fn empty_data_is_fine() {
    assert_eq!(part_sizes(0, 4), [0usize; 0], "there is nothing to do, so `work` isn't called");
}

#[test]
fn the_parts_are_processed_at_the_same_time() {
    let started = Mutex::new(0);
    let changed = Condvar::new();
    let met = Mutex::new(0);
    update_in_parts(&mut [1, 2, 3], 3, |_| {
        let mut n = started.lock().unwrap();
        *n += 1;
        changed.notify_all();
        let (_n, wait) = changed.wait_timeout_while(n, Duration::from_secs(2), |n| *n < 3).unwrap();
        if !wait.timed_out() {
            *met.lock().unwrap() += 1;
        }
    });
    assert_eq!(met.into_inner().unwrap(), 3, "the three parts have to run side by side");
}

#[test]
fn zero_workers_is_a_mistake_of_the_caller() {
    let result = catch_unwind(AssertUnwindSafe(|| update_in_parts(&mut [1], 0, |_| {})));
    assert!(result.is_err());
}
