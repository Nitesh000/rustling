// bulkheads: One slow neighbour
//
// The inside of a ship is divided by walls, the bulkheads. A hole floods one
// room and not the ship. Services need the same: each dependency gets its own
// limited number of calls. When one of them hangs, only its own room is full.
//
// A `Semaphore` holds a number of permits. `acquire` waits for a free one, and
// dropping the permit gives it back:
//
//     let semaphore = Semaphore::new(5);
//     let _permit = semaphore.acquire().await;    // at most 5 at a time
//
// Last night the recommendations service became slow. It is a nice extra on
// the page, nothing more. But for an hour nobody could pay, although the
// payment service was healthy, and requests piled up without end.
//
// YOUR TASK: repair `Bulkheads`. Each dependency has its own limit, and a call
// waits at most `max_wait` for its turn. After that it is rejected with `Full`.
//
// Check it:  cargo run -- check bulkheads
// Stuck?     cargo run -- hint bulkheads

use std::time::Duration;
use tokio::sync::Semaphore;

#[derive(Debug, PartialEq)]
pub enum Rejected {
    /// No permit became free in time. Answer with a fallback or a 503.
    Full,
    /// Nobody configured a limit for this dependency.
    Unknown,
}

pub struct Bulkheads {
    names: Vec<&'static str>,
    permits: Semaphore,
    max_wait: Duration,
}

impl Bulkheads {
    /// `limits` says how many calls may run at a time for each dependency.
    pub fn new(limits: &[(&'static str, usize)], max_wait: Duration) -> Self {
        let names = limits.iter().map(|(name, _)| *name).collect();
        let permits = Semaphore::new(limits.iter().map(|(_, limit)| limit).sum());
        println!("bulkheads ready, max wait {max_wait:?}");
        Bulkheads {
            names,
            permits,
            max_wait,
        }
    }

    /// Runs `call` as soon as the dependency has a free place.
    pub async fn run<T>(&self, name: &str, call: impl Future<Output = T>) -> Result<T, Rejected> {
        if !self.names.contains(&name) {
            return Err(Rejected::Unknown);
        }
        let _permit = self.permits.acquire().await.map_err(|_| Rejected::Full)?;
        Ok(call.await)
    }

    pub fn max_wait(&self) -> Duration {
        self.max_wait
    }
}
