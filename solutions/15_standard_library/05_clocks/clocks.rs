// clocks: Two clocks for two questions (one possible solution)

use std::time::{Duration, Instant, SystemTime};

/// How old a file is. A file that comes from the future, because some clock was
/// wrong, counts as brand new.
pub fn file_age(modified: SystemTime, now: SystemTime) -> Duration {
    // `unwrap` here is a classic: it works until a server corrects its clock.
    now.duration_since(modified).unwrap_or_default()
}

/// Shows a duration for people: "350ms", "2.5s", "3m 05s", "2h 00m".
pub fn show(duration: Duration) -> String {
    let seconds = duration.as_secs();
    match seconds {
        0 => format!("{}ms", duration.as_millis()),
        // Whole numbers only. `{:.1}` would round 59.99 up to "60.0s".
        1..60 => format!("{seconds}.{}s", duration.subsec_millis() / 100),
        60..3600 => format!("{}m {:02}s", seconds / 60, seconds % 60),
        _ => format!("{}h {:02}m", seconds / 3600, seconds % 3600 / 60),
    }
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
        let allowed = self.remaining(now).is_zero();
        if allowed {
            self.last_use = Some(now);
        }
        allowed
    }

    /// How long to wait until `try_use` works again. Zero if it works now.
    pub fn remaining(&self, now: Instant) -> Duration {
        // No last use means no waiting.
        self.last_use.map_or(Duration::ZERO, |last| {
            self.pause.saturating_sub(now.saturating_duration_since(last))
        })
    }
}
