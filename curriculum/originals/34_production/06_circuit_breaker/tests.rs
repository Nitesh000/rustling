// circuit_breaker: Test the circuit breaker
//
// When a service that you call is down, every call waits for its timeout, and
// soon your own service hangs as well. A circuit breaker stops that. After some
// failures in a row it "opens" and refuses calls at once. After a while it lets
// one call through as a probe. If that works, everything is back to normal.
//
//     Closed --(3 failures in a row)--> Open --(10 s later)--> HalfOpen
//       ^                                ^                        |
//       +--------- probe works ----------+----- probe fails ------+
//
// The breaker never looks at a clock. The caller passes the time in, so tests
// can jump forward by 10 seconds without waiting.
//
// YOUR TASK: circuit_breaker.rs is correct. We also have versions of it with a
// bug in each. Write tests that pass on the correct code and fail on every bug.
//
// Check it:  cargo run -- check circuit_breaker
// Stuck?     cargo run -- hint circuit_breaker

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

// TODO: more tests
