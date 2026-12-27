// health_checks: Alive or ready? (one possible solution)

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
    // It could answer, so it is alive. Nothing else belongs in here.
    StatusCode::OK
}

async fn readyz(State(health): State<Arc<Health>>) -> (StatusCode, Json<Value>) {
    // Copied out in a statement of its own: the lock must not live across an await.
    let phase = *health.phase.lock().unwrap();
    let not_running = match phase {
        Phase::Starting => Some("starting"),
        Phase::Stopping => Some("stopping"),
        Phase::Running => None,
    };
    if let Some(status) = not_running {
        let body = json!({"status": status, "checks": {}});
        return (StatusCode::SERVICE_UNAVAILABLE, Json(body));
    }

    // All at once: with ten checks one after the other, the probe itself
    // would run into its timeout.
    let limit = health.limit;
    let runs = health.checks.iter().map(|check| async move {
        let result = match tokio::time::timeout(limit, (check.run)()).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(message)) => Err(message),
            Err(_) => Err("timeout".to_string()),
        };
        (check, result)
    });

    let (mut status, mut code) = ("ready", StatusCode::OK);
    let mut checks = serde_json::Map::new();
    for (check, result) in futures::future::join_all(runs).await {
        if result.is_err() && check.required {
            (status, code) = ("unavailable", StatusCode::SERVICE_UNAVAILABLE);
        } else if result.is_err() && status == "ready" {
            status = "degraded";
        }
        let text = result.err().unwrap_or_else(|| "ok".to_string());
        checks.insert(check.name.to_string(), Value::String(text));
    }
    (code, Json(json!({"status": status, "checks": checks})))
}
