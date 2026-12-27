use prometheus_metrics::*;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

fn metrics() -> (HttpMetrics, Arc<AtomicU64>) {
    let millis = Arc::new(AtomicU64::new(0));
    let m = millis.clone();
    let clock = Box::new(move || Duration::from_millis(m.load(Ordering::SeqCst)));
    (HttpMetrics::new(clock).unwrap(), millis)
}

fn get<'a>(path: &'a str) -> Request<'a> {
    Request {
        method: "GET",
        path,
        route: "/users/{id}",
    }
}

fn assert_line(text: &str, line: &str, why: &str) {
    assert!(
        text.lines().any(|l| l == line),
        "{why}\nmissing line: {line}\nexported:\n{text}"
    );
}

#[test]
fn a_thousand_users_are_one_time_series() {
    let (m, _) = metrics();
    for id in 0..1000 {
        m.observe(&get(&format!("/users/{id}")), || Ok::<_, ()>(200))
            .unwrap();
    }
    let text = m.export().unwrap();
    let series = text
        .lines()
        .filter(|l| l.starts_with("http_requests_total{"))
        .count();
    assert_eq!(
        series, 1,
        "every series costs memory in Prometheus, so a label must not have a value per user"
    );
    assert_line(
        &text,
        r#"http_requests_total{method="GET",route="/users/{id}",status="200"} 1000"#,
        "all requests of a route are counted together",
    );
}

#[test]
fn durations_are_seconds() {
    let (m, clock) = metrics();
    m.observe(&get("/users/1"), || {
        clock.fetch_add(20, Ordering::SeqCst);
        Ok::<_, ()>(200)
    })
    .unwrap();
    let text = m.export().unwrap();
    let labels = r#"method="GET",route="/users/{id}""#;
    let sum = format!("http_request_duration_seconds_sum{{{labels}}} 0.02");
    assert_line(
        &text,
        &sum,
        "the request took 20 ms, and the name says seconds",
    );
    let bucket = format!("http_request_duration_seconds_bucket{{{labels},le=\"0.025\"}} 1");
    assert_line(&text, &bucket, "20 ms belong into the bucket up to 25 ms");
}

#[test]
fn failures_are_counted_and_passed_on() {
    let (m, clock) = metrics();
    let result = m.observe(&get("/users/1"), || {
        clock.fetch_add(3000, Ordering::SeqCst);
        Err("database down")
    });
    assert_eq!(
        result,
        Err("database down"),
        "the caller still needs the error"
    );
    m.observe(&get("/users/2"), || Ok::<_, ()>(404)).unwrap();
    let text = m.export().unwrap();
    let line = |s: u16| {
        format!(r#"http_requests_total{{method="GET",route="/users/{{id}}",status="{s}"}} 1"#)
    };
    assert_line(&text, &line(500), "a failed handler counts as status 500");
    assert_line(&text, &line(404), "other statuses keep their number");
    assert_line(
        &text,
        r#"http_request_duration_seconds_count{method="GET",route="/users/{id}"} 2"#,
        "failed requests are often the slow ones: measure them too",
    );
}

#[test]
fn the_gauge_comes_back_to_zero() {
    let (m, _) = metrics();
    m.observe(&get("/users/1"), || {
        assert_line(
            &m.export().unwrap(),
            "http_requests_in_flight 1",
            "one request is running",
        );
        Ok::<_, ()>(200)
    })
    .unwrap();
    assert_line(
        &m.export().unwrap(),
        "http_requests_in_flight 0",
        "after a normal request",
    );

    let _ = m.observe(&get("/users/1"), || Err("oh no"));
    assert_line(
        &m.export().unwrap(),
        "http_requests_in_flight 0",
        "after a failed request",
    );

    let crash = catch_unwind(AssertUnwindSafe(|| {
        let _ = m.observe(&get("/users/1"), || -> Result<u16, ()> {
            panic!("this panic is part of the test")
        });
    }));
    assert!(crash.is_err(), "a panic is not swallowed here");
    assert_line(
        &m.export().unwrap(),
        "http_requests_in_flight 0",
        "after a handler that panicked",
    );
}
