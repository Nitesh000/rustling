// rate_limits: One guest must not eat the whole buffet
//
// One client with a broken loop can send more requests than all others
// together. A rate limit gives everybody a share. The crate `governor` keeps
// a budget that fills up again little by little:
//
//     // 60 per minute: one new request per second, at most 60 saved up
//     let quota = Quota::per_minute(nonzero!(60u32));
//     let limiter = RateLimiter::direct(quota);       // one budget for all
//     let limiter = RateLimiter::keyed(quota);        // one budget per key
//     limiter.check_key(&key)    // Ok(_), or Err(not_until)
//
// A refused client gets the status 429 Too Many Requests, and the header
// `retry-after: <seconds>` says when it is worth trying again. Good clients
// listen to it. If the number is too small, they come back too early and are
// refused again. So round up, never down.
//
// The limiter asks a clock for the time. The tests bring one they can turn.
//
// YOUR TASK: write the middleware `limit`.
//   - The client is known by the header `x-api-key`. Without one: 401.
//   - Every key has its own budget.
//   - A refusal is a 429 with `retry-after` in whole seconds, rounded up.
//
// Check it:  cargo run -- check rate_limits
// Stuck?     cargo run -- hint rate_limits

use std::num::NonZeroU32;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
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
    Router::new()
        .route("/search", get(|| async { "found" }))
        .route_layer(from_fn_with_state(Arc::new(limiter), limit))
        .route("/health", get(|| async { "ok" }))
}

async fn limit<C>(State(limiter): State<Arc<Limiter<C>>>, request: Request, next: Next) -> Response
where
    C: Clock + Send + Sync + 'static,
    C::Instant: Send + Sync,
{
    // TODO: everybody passes
    let _ = limiter;
    next.run(request).await
}
