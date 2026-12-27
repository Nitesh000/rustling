use std::num::NonZeroU32;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use governor::clock::FakeRelativeClock;
use rate_limits::app;
use tower::ServiceExt;

fn start(per_minute: u32) -> (Router, FakeRelativeClock) {
    let clock = FakeRelativeClock::default();
    (app(NonZeroU32::new(per_minute).unwrap(), clock.clone()), clock)
}

/// The status and the retry-after header ("" if there is none).
async fn get(app: &Router, uri: &str, key: Option<&str>) -> (u16, String) {
    let mut request = Request::get(uri);
    if let Some(key) = key {
        request = request.header("x-api-key", key);
    }
    let response = app.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
    let wait =
        response.headers().get("retry-after").map_or("", |v| v.to_str().unwrap()).to_string();
    (response.status().as_u16(), wait)
}

async fn search(app: &Router, key: &str) -> (u16, String) {
    get(app, "/search", Some(key)).await
}

const FOUND: (u16, String) = (200, String::new());

#[tokio::test]
async fn the_budget_runs_out() {
    let (app, _clock) = start(3);
    for i in 1..=3 {
        assert_eq!(search(&app, "ada").await, FOUND, "request {i} of 3 is within the limit");
    }
    let (status, wait) = search(&app, "ada").await;
    assert_eq!(status, 429, "the fourth request within a minute");
    assert_eq!(wait, "20", "3 per minute is one every 20 seconds");
}

#[tokio::test]
async fn everybody_has_their_own_budget() {
    let (app, _clock) = start(1);
    assert_eq!(search(&app, "ada").await, FOUND);
    assert_eq!(search(&app, "ada").await.0, 429);
    assert_eq!(search(&app, "bob").await, FOUND, "Bob must not pay for Ada's requests");
}

#[tokio::test]
async fn whoever_waits_as_told_gets_in() {
    let (app, clock) = start(24); // one every 2.5 seconds
    for _ in 0..24 {
        assert_eq!(search(&app, "ada").await, FOUND);
    }
    let (status, wait) = search(&app, "ada").await;
    assert_eq!((status, wait.as_str()), (429, "3"), "2.5 seconds, rounded up to whole seconds");
    clock.advance(Duration::from_secs(2));
    assert_eq!(
        search(&app, "ada").await,
        (429, "1".into()),
        "half a second is left, and 0 would be wrong"
    );
    clock.advance(Duration::from_secs(1));
    assert_eq!(search(&app, "ada").await, FOUND, "3 seconds later there is room for one more");
}

#[tokio::test]
async fn no_key_no_search() {
    let (app, _clock) = start(1);
    for _ in 0..3 {
        assert_eq!(get(&app, "/search", None).await.0, 401);
    }
}

#[tokio::test]
async fn the_health_check_has_no_limit() {
    let (app, _clock) = start(1);
    for _ in 0..5 {
        assert_eq!(get(&app, "/health", None).await.0, 200);
    }
}
