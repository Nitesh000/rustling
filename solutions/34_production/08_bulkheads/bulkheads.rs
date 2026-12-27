// bulkheads: One slow neighbour (one possible solution)

use std::collections::HashMap;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::timeout;

#[derive(Debug, PartialEq)]
pub enum Rejected {
    /// No permit became free in time. Answer with a fallback or a 503.
    Full,
    /// Nobody configured a limit for this dependency.
    Unknown,
}

pub struct Bulkheads {
    rooms: HashMap<&'static str, Semaphore>,
    max_wait: Duration,
}

impl Bulkheads {
    /// `limits` says how many calls may run at a time for each dependency.
    pub fn new(limits: &[(&'static str, usize)], max_wait: Duration) -> Self {
        let rooms = limits
            .iter()
            .map(|&(name, limit)| (name, Semaphore::new(limit)))
            .collect();
        Bulkheads { rooms, max_wait }
    }

    /// Runs `call` as soon as the dependency has a free place.
    pub async fn run<T>(&self, name: &str, call: impl Future<Output = T>) -> Result<T, Rejected> {
        let room = self.rooms.get(name).ok_or(Rejected::Unknown)?;
        // The limit is for the wait only. How long the call itself may take is
        // the business of the caller.
        let _permit = match timeout(self.max_wait, room.acquire()).await {
            Ok(Ok(permit)) => permit,
            // Nobody closes our semaphores, but if so there is no place either.
            Ok(Err(_)) | Err(_) => return Err(Rejected::Full),
        };
        Ok(call.await)
    }

    pub fn max_wait(&self) -> Duration {
        self.max_wait
    }
}
