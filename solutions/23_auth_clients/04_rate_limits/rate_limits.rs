// rate_limits: One guest must not eat the whole buffet (one possible solution)

use std::num::NonZeroU32;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use governor::clock::Clock;
use governor::middleware::NoOpMiddleware;
use governor::state::keyed::DefaultKeyedStateStore;
use governor::{Quota, RateLimiter};

/// One budget per key, and a clock.
pub type Limiter<C> =
    RateLimiter<String, DefaultKeyedStateStore<String>, C, NoOpMiddleware<<C as Clock>::Instant>>;

pub fn app<C>(per_minute: NonZeroU32, clock: C) -> Router
where
    C: Clock + Send + Sync + 'static,
    C::Instant: Send + Sync,
{
    let quota = Quota::per_minute(per_minute);
    let limiter: Limiter<C> = RateLimiter::new(quota, DefaultKeyedStateStore::default(), clock);
    // One limiter for the whole life of the app. If it were made inside `limit`,
    // every request would start with a full budget.
    Router::new()
        .route("/search", get(|| async { "found" }))
        .route_layer(from_fn_with_state(Arc::new(limiter), limit))
        .route("/health", get(|| async { "ok" }))
}

// In a real service the key is checked before this point. Otherwise a client
// just invents a new key for every request and gets a new budget each time.
// The limiter also remembers every key: call `retain_recent` now and then.
async fn limit<C>(State(limiter): State<Arc<Limiter<C>>>, request: Request, next: Next) -> Response
where
    C: Clock + Send + Sync + 'static,
    C::Instant: Send + Sync,
{
    let Some(key) = request.headers().get("x-api-key").and_then(|v| v.to_str().ok()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    match limiter.check_key(&key.to_string()) {
        Ok(_) => next.run(request).await,
        Err(not_until) => {
            let wait = not_until.wait_time_from(limiter.clock().now());
            // `as_secs` alone rounds down: 2.5 seconds would become 2.
            let seconds = wait.as_millis().div_ceil(1000);
            (StatusCode::TOO_MANY_REQUESTS, [(header::RETRY_AFTER, seconds.to_string())])
                .into_response()
        }
    }
}
