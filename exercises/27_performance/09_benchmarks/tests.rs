use benchmarks::{Summary, Verdict, compare, measure, median, summarize};
use std::cell::Cell;

#[test]
fn measure_warms_up_and_divides_by_the_rounds() {
    let (time, calls, looks) = (Cell::new(1000), Cell::new(0), Cell::new(0));
    let samples = measure(
        || {
            looks.set(looks.get() + 1);
            time.get()
        },
        || {
            // The first three calls are slow, like in real life.
            time.set(time.get() + if calls.get() < 3 { 5000 } else { 30 });
            calls.set(calls.get() + 1);
        },
        3,
        4,
        10,
    );
    assert_eq!(calls.get(), 3 + 4 * 10, "3 calls to warm up, then 4 samples of 10 rounds");
    assert_eq!(looks.get(), 4 * 2, "look at the clock twice per sample, not in every round");
    assert_eq!(samples, [30.0; 4], "the slow first calls must not be in the samples");
}

#[test]
fn samples_can_be_fractions() {
    let time = Cell::new(0);
    let calls = Cell::new(0);
    let work = || {
        calls.set(calls.get() + 1);
        time.set(calls.get() / 2); // one nanosecond for two calls
    };
    assert_eq!(measure(|| time.get(), work, 0, 2, 4), [0.5, 0.5], "divide as f64, not as whole numbers");
}

#[test]
fn median_is_the_middle() {
    assert_eq!(median(&[3.0, 100.0, 1.0]), Some(3.0), "sort first");
    assert_eq!(median(&[4.0, 1.0, 2.0, 100.0]), Some(3.0), "the average of the two in the middle");
    assert_eq!(median(&[5.0]), Some(5.0));
    assert_eq!(median(&[]), None);
}

#[test]
fn one_hiccup_changes_nothing() {
    assert_eq!(summarize(&[10.0, 11.0, 12.0, 13.0, 99.0]), Some(Summary { median: 12.0, spread: 1.0 }));
    assert_eq!(summarize(&[]), None);
}

fn result(median: f64, spread: f64) -> Summary {
    Summary { median, spread }
}

#[test]
fn clear_differences() {
    assert_eq!(compare(result(100.0, 2.0), result(50.0, 1.0)), Verdict::Faster(2.0));
    assert_eq!(compare(result(50.0, 1.0), result(100.0, 2.0)), Verdict::Slower(2.0));
}

#[test]
fn noise_is_not_a_result() {
    assert_eq!(compare(result(100.0, 5.0), result(90.0, 1.0)), Verdict::Unclear, "the old result alone is too noisy");
    assert_eq!(compare(result(100.0, 1.0), result(90.0, 5.0)), Verdict::Unclear, "the new result alone is too noisy");
    assert_eq!(compare(result(100.0, 1.0), result(97.0, 1.0)), Verdict::Unclear, "exactly 3 times the spread is not more than it");
    assert_eq!(compare(result(100.0, 0.0), result(99.5, 0.0)), Verdict::Unclear, "half a percent is too little to trust");
}
