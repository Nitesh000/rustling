// clocks: Two clocks for two questions
//
//     Instant       a stopwatch: only good for "how long did it take?"
//     SystemTime    the clock on the wall: "what time is it?"
//
// People and servers correct the clock on the wall, so it can jump, even
// backwards. That is why `later.duration_since(earlier)` of a `SystemTime`
// returns a `Result`. Never measure a duration with it.
//
// A `Duration` is a length of time: `Duration::from_millis(1500)`. It can't be
// negative, and `a - b` panics if `b` is larger.
//
// A function that asks the clock itself is hard to test. Better: the caller
// passes `now` in. Then a test can move the time forward without waiting.
//
// YOUR TASK: write the three parts.
//
// Check it:  cargo run -- check clocks
// Stuck?     cargo run -- hint clocks

use std::time::{Duration, Instant, SystemTime};

/// How old a file is. A file that comes from the future, because some clock was
/// wrong, counts as brand new.
pub fn file_age(modified: SystemTime, now: SystemTime) -> Duration {
    todo!("the time from {modified:?} to {now:?}")
}

/// Shows a duration for people: "350ms", "2.5s", "3m 05s", "2h 00m".
///
/// Below a second milliseconds, below a minute seconds with one digit after the
/// point, below an hour minutes and seconds. What doesn't fit is cut off, not
/// rounded: 59.99 seconds are "59.9s".
pub fn show(duration: Duration) -> String {
    todo!("show {duration:?}")
}

/// Allows something once, and then again after a pause.
pub struct Cooldown {
    pause: Duration,
    last_use: Option<Instant>,
}

impl Cooldown {
    pub fn new(pause: Duration) -> Cooldown {
        Cooldown { pause, last_use: None }
    }

    /// Returns true if it is allowed at the time `now`, and starts the pause.
    /// A refused try doesn't make the pause any longer.
    pub fn try_use(&mut self, now: Instant) -> bool {
        todo!("last use {:?}, pause {:?}, now {now:?}", self.last_use, self.pause)
    }

    /// How long to wait until `try_use` works again. Zero if it works now.
    pub fn remaining(&self, now: Instant) -> Duration {
        todo!("the rest of the pause at {now:?}")
    }
}
