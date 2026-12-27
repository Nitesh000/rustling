// circuit_breaker: Test the circuit breaker (one possible solution)

use circuit_breaker::{Breaker, State};
use std::time::Duration;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn breaker() -> Breaker {
    Breaker::new(3, ms(10_000))
}

#[test]
fn a_new_breaker_lets_calls_through() {
    let mut b = breaker();
    assert!(b.allow(ms(0)));
    assert_eq!(b.state(), State::Closed);
}

/// A breaker that opened at the time `at`.
fn opened(at: Duration) -> Breaker {
    let mut b = breaker();
    for _ in 0..3 {
        assert!(b.allow(at));
        b.record(at, false);
    }
    assert_eq!(b.state(), State::Open);
    b
}

#[test]
fn it_opens_at_the_third_failure() {
    let mut b = breaker();
    b.record(ms(1), false);
    b.record(ms(2), false);
    assert_eq!(b.state(), State::Closed);
    b.record(ms(3), false);
    assert_eq!(b.state(), State::Open);
    assert!(!b.allow(ms(4)));
}

#[test]
fn only_failures_in_a_row_count() {
    let mut b = breaker();
    for success in [false, false, true, false, false] {
        b.record(ms(1), success);
    }
    assert_eq!(b.state(), State::Closed);
}

#[test]
fn after_the_wait_exactly_one_probe_goes_out() {
    let mut b = opened(ms(500));
    assert!(!b.allow(ms(10_499)), "one millisecond too early");
    assert!(b.allow(ms(10_500)));
    assert_eq!(b.state(), State::HalfOpen);
    assert!(!b.allow(ms(10_501)), "the probe has no result yet");
}

#[test]
fn a_good_probe_closes_it_with_a_fresh_count() {
    let mut b = opened(ms(0));
    assert!(b.allow(ms(10_000)));
    b.record(ms(10_050), true);
    assert_eq!(b.state(), State::Closed);
    b.record(ms(10_100), false);
    b.record(ms(10_200), false);
    assert_eq!(b.state(), State::Closed, "two new failures are not three");
}

#[test]
fn a_failed_probe_starts_the_wait_again() {
    let mut b = opened(ms(0));
    assert!(b.allow(ms(10_000)));
    b.record(ms(12_000), false);
    assert_eq!(b.state(), State::Open);
    assert!(!b.allow(ms(21_999)));
    assert!(b.allow(ms(22_000)));
}

#[test]
fn late_results_change_nothing() {
    for success in [true, false] {
        let mut b = opened(ms(0));
        b.record(ms(5_000), success); // this call started before the opening
        assert_eq!(b.state(), State::Open);
        assert!(!b.allow(ms(9_999)));
        assert!(b.allow(ms(10_000)));
    }
}
