// health_checks: Alive or ready?
//
// Kubernetes and load balancers ask every server two different questions:
//
//     GET /livez    Is the process stuck?      No good answer: it is restarted.
//     GET /readyz   Can it do its work now?    503: it gets no new requests.
//
// Mixing them up is a classic outage. If liveness checks the database, a short
// database problem makes the platform restart every server at the same time.
//
// YOUR TASK: write the two handlers.
//
// `/livez` always answers 200. `/readyz` runs all checks at the same time,
// each with the time limit `limit`, and answers with JSON:
//
//     {"status": "ready", "checks": {"database": "ok", "cache": "timeout"}}
//
// A check is "ok", "timeout", or the error message it returned. The status is
//
//     "starting" or "stopping"  if the phase says so        code 503
//     "unavailable"             if a required check failed  code 503
//     "degraded"                if an optional one failed   code 200
//     "ready"                   otherwise                   code 200
//
// While starting or stopping no checks run, and "checks" is empty: {}.
//
// Check it:  cargo run -- check health_checks
// Stuck?     cargo run -- hint health_checks

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use futures::future::BoxFuture;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    Starting,
    Running,
    Stopping,
}

pub struct Check {
    pub name: &'static str,
    /// Without the database nothing works. Without the cache we are only slow.
    pub required: bool,
    pub run: Box<dyn Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync>,
}

pub struct Health {
    pub phase: Mutex<Phase>,
    pub checks: Vec<Check>,
    pub limit: Duration,
}

pub fn router(health: Arc<Health>) -> Router {
    Router::new()
        .route("/livez", get(livez))
        .route("/readyz", get(readyz))
        .with_state(health)
}

async fn livez() -> StatusCode {
    todo!("say that the process is alive")
}

async fn readyz(State(health): State<Arc<Health>>) -> (StatusCode, Json<Value>) {
    let phase = *health.phase.lock().unwrap();
    todo!(
        "phase {phase:?}: run {} checks and build {}",
        health.checks.len(),
        json!({})
    )
}
