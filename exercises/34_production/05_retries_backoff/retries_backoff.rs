// retries_backoff: Retry without making it worse
//
// Networks fail for a moment all the time, so clients try again. Simple retry
// loops have made many small outages big: a thousand clients that repeat their
// request at the same moment keep a weak server down. Good clients
//
//   - wait longer each time: base, 2 x base, 4 x base, ... up to a cap,
//   - choose the wait at random between zero and that value ("full jitter"),
//     so that they don't all come back together,
//   - never repeat a request that can not succeed, like a wrong password,
//   - respect it when the server says how long to wait,
//   - give up when nobody is waiting for the answer any more.
//
// YOUR TASK: write the three functions.
//
// Check it:  cargo run -- check retries_backoff
// Stuck?     cargo run -- hint retries_backoff

use rand::Rng;
use std::time::Duration;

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
        todo!("the ceiling of retry {retry}")
    }

    /// A random wait between zero and the ceiling, both included.
    pub fn delay(&self, retry: u32, rng: &mut impl Rng) -> Duration {
        todo!("a random wait for retry {retry} from {}", rng.next_u32())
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
    let first = op().await;
    todo!(
        "retry with {policy:?} and {}, worked: {}",
        rng.next_u32(),
        first.is_ok()
    )
}
