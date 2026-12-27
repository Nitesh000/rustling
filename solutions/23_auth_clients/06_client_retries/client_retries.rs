// client_retries: Try again, but politely (one possible solution)

use std::time::Duration;

use reqwest::{Client, Method, Request, Response, StatusCode, header};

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
        // Doubling gets out of hand quickly, so every step has to saturate.
        let factor = 2u32.saturating_pow(attempt.saturating_sub(1));
        let longest = self.base.saturating_mul(factor).min(self.max_delay);
        longest.mul_f64(random).max(retry_after.unwrap_or_default())
    }
}

/// May this request arrive twice? (Rule 2)
pub fn may_repeat(request: &Request) -> bool {
    matches!(*request.method(), Method::GET | Method::HEAD | Method::PUT | Method::DELETE)
        || request.headers().contains_key("idempotency-key")
}

fn may_get_better(result: &reqwest::Result<Response>) -> bool {
    match result {
        Ok(response) => matches!(
            response.status(),
            StatusCode::TOO_MANY_REQUESTS
                | StatusCode::BAD_GATEWAY
                | StatusCode::SERVICE_UNAVAILABLE
                | StatusCode::GATEWAY_TIMEOUT
        ),
        // `is_builder` would mean that our own request is broken.
        Err(e) => !e.is_builder(),
    }
}

/// `retry-after` can also be a date. We treat that like a missing header.
fn retry_after(result: &reqwest::Result<Response>) -> Option<Duration> {
    let value = result.as_ref().ok()?.headers().get(header::RETRY_AFTER)?;
    Some(Duration::from_secs(value.to_str().ok()?.parse().ok()?))
}

/// Sends the request by the five rules. When nothing helps, the caller gets the
/// last answer or the last error as it is.
pub async fn send(
    client: &Client,
    request: Request,
    policy: &RetryPolicy,
) -> reqwest::Result<Response> {
    if may_repeat(&request) {
        // The last attempt is below the loop, because nothing comes after it.
        for attempt in 1..policy.attempts {
            let Some(copy) = request.try_clone() else { break };
            let result = client.execute(copy).await;
            if !may_get_better(&result) {
                return result;
            }
            tokio::time::sleep(policy.delay(attempt, jitter(), retry_after(&result))).await;
        }
    }
    client.execute(request).await
}

/// A different number between 0.0 and 1.0 each time. (A hasher with a random
/// seed is good enough here. Never use it for secrets.)
pub fn jitter() -> f64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(()) as f64 / u64::MAX as f64
}
