// A late failure of an old call makes it stay open for longer

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    /// Everything is fine, calls go through.
    Closed,
    /// The other side is down, calls are refused.
    Open,
    /// One call is on its way to find out whether the other side is back.
    HalfOpen,
}

pub struct Breaker {
    /// So many failures in a row open the breaker.
    max_failures: u32,
    /// So long it stays open before one call may try again.
    open_for: Duration,
    state: State,
    failures: u32,
    opened_at: Duration,
}

impl Breaker {
    pub fn new(max_failures: u32, open_for: Duration) -> Self {
        Breaker {
            max_failures,
            open_for,
            state: State::Closed,
            failures: 0,
            opened_at: Duration::ZERO,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// May a call start now? If the answer is yes, the caller has to report
    /// the result with `record`.
    pub fn allow(&mut self, now: Duration) -> bool {
        match self.state {
            State::Closed => true,
            State::Open if now >= self.opened_at + self.open_for => {
                self.state = State::HalfOpen;
                true
            }
            State::Open => false,
            // The probe is still running.
            State::HalfOpen => false,
        }
    }

    /// Reports how a call ended.
    pub fn record(&mut self, now: Duration, success: bool) {
        match (self.state, success) {
            // A late result of a call that started before the breaker opened.
            (State::Open, false) => self.opened_at = now,
            (State::Open, true) => {}
            (_, true) => {
                self.state = State::Closed;
                self.failures = 0;
            }
            (State::HalfOpen, false) => self.open(now),
            (State::Closed, false) => {
                self.failures += 1;
                if self.failures >= self.max_failures {
                    self.open(now);
                }
            }
        }
    }

    fn open(&mut self, now: Duration) {
        self.state = State::Open;
        self.opened_at = now;
    }
}
