use axum::body::{Body, to_bytes};
use axum::http::Request;
use health_checks::*;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::Instant;
use tower::ServiceExt;

const LIMIT: Duration = Duration::from_secs(1);

fn answers(name: &'static str, required: bool, result: Result<(), &'static str>) -> Check {
    Check {
        name,
        required,
        run: Box::new(move || Box::pin(async move { result.map_err(String::from) })),
    }
}

fn hangs(name: &'static str, required: bool) -> Check {
    Check {
        name,
        required,
        run: Box::new(|| Box::pin(std::future::pending())),
    }
}

async fn ask(phase: Phase, checks: Vec<Check>, path: &str) -> (u16, Value) {
    let app = router(Arc::new(Health {
        phase: Mutex::new(phase),
        checks,
        limit: LIMIT,
    }));
    let response = app
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), 10_000).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[tokio::test(start_paused = true)]
async fn ready_when_all_checks_pass() {
    let checks = vec![
        answers("database", true, Ok(())),
        answers("cache", false, Ok(())),
    ];
    let want = json!({"status": "ready", "checks": {"database": "ok", "cache": "ok"}});
    assert_eq!(ask(Phase::Running, checks, "/readyz").await, (200, want));
}

#[tokio::test(start_paused = true)]
async fn a_broken_database_takes_the_server_out_but_does_not_restart_it() {
    let checks = || {
        vec![
            answers("database", true, Err("connection refused")),
            answers("cache", false, Ok(())),
        ]
    };
    let want = json!({"status": "unavailable", "checks": {"database": "connection refused", "cache": "ok"}});
    assert_eq!(ask(Phase::Running, checks(), "/readyz").await, (503, want));
    let (code, _) = ask(Phase::Running, checks(), "/livez").await;
    assert_eq!(
        code, 200,
        "a restart does not repair the database, it only adds a second outage"
    );
}

#[tokio::test(start_paused = true)]
async fn liveness_never_waits_for_a_check() {
    let start = Instant::now();
    assert_eq!(
        ask(Phase::Running, vec![hangs("database", true)], "/livez")
            .await
            .0,
        200
    );
    assert_eq!(start.elapsed(), Duration::ZERO);
    assert_eq!(
        ask(Phase::Starting, vec![], "/livez").await.0,
        200,
        "a slow start is not a crash"
    );
}

#[tokio::test(start_paused = true)]
async fn an_optional_check_only_degrades() {
    let checks = vec![
        answers("cache", false, Err("down")),
        answers("database", true, Ok(())),
    ];
    let want = json!({"status": "degraded", "checks": {"database": "ok", "cache": "down"}});
    assert_eq!(ask(Phase::Running, checks, "/readyz").await, (200, want));
}

#[tokio::test(start_paused = true)]
async fn unavailable_wins_over_degraded_in_any_order() {
    let (db, cache) = (
        || answers("database", true, Err("x")),
        || answers("cache", false, Err("y")),
    );
    for checks in [vec![db(), cache()], vec![cache(), db()]] {
        let (code, body) = ask(Phase::Running, checks, "/readyz").await;
        assert_eq!((code, &body["status"]), (503, &json!("unavailable")));
    }
}

#[tokio::test(start_paused = true)]
async fn slow_checks_run_into_the_limit_together() {
    let start = Instant::now();
    let checks = vec![
        hangs("database", true),
        hangs("cache", false),
        hangs("search", false),
    ];
    let (code, body) = ask(Phase::Running, checks, "/readyz").await;
    assert_eq!(code, 503);
    assert_eq!(
        body["checks"],
        json!({"database": "timeout", "cache": "timeout", "search": "timeout"})
    );
    assert!(
        start.elapsed() < LIMIT * 2,
        "the checks ran one after the other: {:?}",
        start.elapsed()
    );
}

#[tokio::test(start_paused = true)]
async fn no_requests_while_starting_or_stopping() {
    for (phase, name) in [(Phase::Starting, "starting"), (Phase::Stopping, "stopping")] {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let check = Check {
            name: "database",
            required: true,
            run: Box::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
                Box::pin(async { Ok(()) })
            }),
        };
        let want = json!({"status": name, "checks": {}});
        assert_eq!(ask(phase, vec![check], "/readyz").await, (503, want));
        assert_eq!(
            calls.load(Ordering::SeqCst),
            0,
            "no checks run while {name}"
        );
    }
}
