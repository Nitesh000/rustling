// client_retries: Try again, but politely
//
// Networks fail for a second all the time, so trying again is useful. Done
// badly, it makes things worse. These rules are the result of real outages:
//
// 1. Only repeat what can get better: no answer, 429 (too many requests), 502,
//    503 and 504. A 400 or 404 will be the same next time.
// 2. Only repeat what may safely happen twice. If a "pay 100" got no answer,
//    maybe only the answer was lost. GET, HEAD, PUT and DELETE are safe by
//    definition. POST and PATCH only if they carry an `idempotency-key` header:
//    the server uses it to recognize the second copy.
// 3. Wait longer each time: base, 2 x base, 4 x base ... up to a limit. If the
//    server says how long (`retry-after: 3`), wait at least that long.
// 4. Add randomness ("jitter"). If 1000 clients lose their server at the same
//    moment, they must not all come back at the same moment.
// 5. Give up after a few attempts.
//
// YOUR TASK: write the three functions.
//
// Check it:  cargo run -- check client_retries
// Stuck?     cargo run -- hint client_retries

use std::time::Duration;

use reqwest::{Client, Request, Response};

#[derive(Clone, Debug)]
pub struct RetryPolicy {
    /// How often we try in total, the first time included.
    pub attempts: u32,
    pub base: Duration,
    pub max_delay: Duration,
}

impl RetryPolicy {
    /// How long to wait after attempt number `attempt` (1, 2, 3, ...) failed.
    ///
    /// The upper end is `base`, doubled for each further attempt, at most
    /// `max_delay`. The delay is `random` (0.0 to 1.0) times that. But if the
    /// server said `retry_after`, it is at least that long, whatever the limit.
    pub fn delay(&self, attempt: u32, random: f64, retry_after: Option<Duration>) -> Duration {
        todo!("the delay after attempt {attempt} with {random} and {retry_after:?}")
    }
}

/// May this request arrive twice? (Rule 2)
pub fn may_repeat(request: &Request) -> bool {
    todo!("{}", request.method())
}

/// Sends the request by the five rules. When nothing helps, the caller gets the
/// last answer or the last error as it is.
pub async fn send(
    client: &Client,
    request: Request,
    policy: &RetryPolicy,
) -> reqwest::Result<Response> {
    // TODO: tries only once. `request.try_clone()` makes a copy to send, or
    // None if the body is a stream. Then there is only one attempt.
    let _ = policy;
    client.execute(request).await
}

/// A different number between 0.0 and 1.0 each time. (A hasher with a random
/// seed is good enough here. Never use it for secrets.)
pub fn jitter() -> f64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(()) as f64 / u64::MAX as f64
}
