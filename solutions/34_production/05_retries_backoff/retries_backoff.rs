// retries_backoff: Retry without making it worse (one possible solution)

use rand::{Rng, RngExt};
use std::time::Duration;
use tokio::time::{Instant, sleep};

#[derive(Debug, Clone)]
pub struct RetryPolicy {
    /// All attempts together, so 1 means: never retry.
    pub max_attempts: u32,
    pub base: Duration,
    pub cap: Duration,
    /// Time for everything, attempts and waits.
    pub budget: Duration,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CallError {
    /// A timeout, a broken connection, a 503.
    Transient(String),
    /// A 429. The server tells us the shortest wait.
    RateLimited { retry_after: Duration },
    /// A 400 or 401. The same request will fail again.
    Permanent(String),
}

impl RetryPolicy {
    /// The longest wait before a retry: `base * 2^retry`, but at most `cap`.
    /// The first retry has the number 0. Works for every `retry`.
    pub fn ceiling(&self, retry: u32) -> Duration {
        // `base * 2_u32.pow(retry)` would panic at 32. A client that has been
        // offline for a night gets there.
        2_u32
            .checked_pow(retry)
            .and_then(|factor| self.base.checked_mul(factor))
            .map_or(self.cap, |wait| wait.min(self.cap))
    }

    /// A random wait between zero and the ceiling, both included.
    pub fn delay(&self, retry: u32, rng: &mut impl Rng) -> Duration {
        rng.random_range(Duration::ZERO..=self.ceiling(retry))
    }
}

/// Calls `op` until it succeeds or trying again makes no sense. Then it returns
/// the last error.
///
/// After `RateLimited` the wait is `retry_after` plus the random delay. If the
/// next wait would end after the budget, it gives up at once: sleeping first
/// and failing then helps nobody.
pub async fn retry<T, F, Fut>(
    policy: &RetryPolicy,
    rng: &mut impl Rng,
    mut op: F,
) -> Result<T, CallError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, CallError>>,
{
    let start = Instant::now();
    let mut retry = 0;
    loop {
        let error = match op().await {
            Ok(value) => return Ok(value),
            Err(error @ CallError::Permanent(_)) => return Err(error),
            Err(error) => error,
        };
        let mut wait = policy.delay(retry, rng);
        if let CallError::RateLimited { retry_after } = error {
            // Plus, not max: everybody was told the same time, so without
            // jitter on top they would all come back together.
            wait = wait.saturating_add(retry_after);
        }
        retry += 1;
        let out_of_time = start.elapsed().saturating_add(wait) > policy.budget;
        if retry >= policy.max_attempts || out_of_time {
            return Err(error);
        }
        sleep(wait).await;
    }
}
