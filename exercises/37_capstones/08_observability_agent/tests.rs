use observability_agent::aggregate::{Aggregator, Query, WINDOW_MS};
use observability_agent::alerts::{Alerts, Event, Rule};
use observability_agent::parse::{Kind, Sample, Series, parse_line};
use observability_agent::{Agent, serve};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::UdpSocket;
use tokio_util::sync::CancellationToken;

fn sample(name: &str, tags: &[(&str, &str)], kind: Kind) -> Option<Sample> {
    Some(Sample {
        series: Series::new(name, tags),
        kind,
    })
}

#[test]
fn parse_all_types() {
    assert_eq!(
        parse_line("orders:1|c"),
        sample("orders", &[], Kind::Count(1.0))
    );
    assert_eq!(
        parse_line("queue:4.5|g"),
        sample("queue", &[], Kind::Gauge(4.5))
    );
    assert_eq!(
        parse_line("queue:-4|g"),
        sample("queue", &[], Kind::GaugeChange(-4.0))
    );
    assert_eq!(
        parse_line("queue:+4|g"),
        sample("queue", &[], Kind::GaugeChange(4.0))
    );
    assert_eq!(
        parse_line("checkout:87|ms"),
        sample("checkout", &[], Kind::Timer(87.0))
    );
    assert_eq!(
        parse_line("web.api-v2:1|c"),
        sample("web_api_v2", &[], Kind::Count(1.0))
    );
}

#[test]
fn parse_rates_and_tags() {
    assert_eq!(
        parse_line("a:3|c|@0.1"),
        sample("a", &[], Kind::Count(30.0)),
        "one of ten was sent, so 3 stand for 30"
    );
    assert_eq!(
        parse_line("a:3|ms|@0.1"),
        sample("a", &[], Kind::Timer(3.0)),
        "a sampled request is not slower"
    );
    let want = sample(
        "a",
        &[("shop", "berlin"), ("url", "http://x")],
        Kind::Count(2.0),
    );
    assert_eq!(
        parse_line("a:1|c|#url:http://x,shop:berlin|@0.5"),
        want,
        "sorted, or the same series would exist twice"
    );
    assert_eq!(parse_line("a:1|c|@0.5|#shop:berlin,url:http://x"), want);
    assert_eq!(
        parse_line("a:1|c|#b,c:,b:2"),
        sample("a", &[("b", ""), ("c", "")], Kind::Count(1.0))
    );
}

#[test]
fn parse_refuses_nonsense() {
    for bad in [
        "",
        "a",
        "a:1",
        "a:|c",
        ":1|c",
        "a:x|c",
        "a:1|z",
        "a:-1|c",
        "a:-1|ms",
        "a:NaN|g",
        "a:inf|g",
        "a:1|c|@0",
        "a:1|c|@2",
        "a:1|c|@x",
        "a:1|c|foo",
        "a:1|c|",
        "1a:1|c",
        "a b:1|c",
        "a:1|c|#x y:1",
        "größe:1|g",
    ] {
        assert_eq!(parse_line(bad), None, "{bad:?}");
    }
}

/// An aggregator with (time, line) samples.
fn metrics(lines: &[(i64, &str)]) -> Aggregator {
    let mut m = Aggregator::new(100);
    for (now, line) in lines {
        m.record(*now, parse_line(line).unwrap());
    }
    m
}

fn series(name: &str) -> Series {
    Series::new(name, &[])
}

#[test]
fn metrics_gauges_and_rates() {
    let m = metrics(&[
        (0, "q:10|g"),
        (1, "q:-3|g"),
        (2, "new:+2|g"),
        (0, "c:600|c"),
        (30_000, "c:60|c"),
    ]);
    assert_eq!(m.query(5, &series("q"), Query::Gauge), Some(7.0));
    assert_eq!(m.query(5, &series("new"), Query::Gauge), Some(2.0));
    assert_eq!(m.query(5, &series("nothing"), Query::Gauge), None);
    let rate = |now| m.query(now, &series("c"), Query::Rate);
    assert_eq!(
        rate(30_000),
        Some(11.0),
        "660 in a minute are 11 per second"
    );
    assert_eq!(rate(WINDOW_MS - 1), Some(11.0));
    assert_eq!(
        rate(WINDOW_MS),
        Some(1.0),
        "the first sample is a minute old"
    );
    assert_eq!(rate(WINDOW_MS * 5), Some(0.0));
}

#[test]
fn metrics_percentiles() {
    let mut m = Aggregator::new(10);
    // 100 down to 1: the order of arrival is not the order of size.
    for ms in (1..=100).rev() {
        m.record(0, parse_line(&format!("t:{ms}|ms")).unwrap());
    }
    let p = |p| m.query(1, &series("t"), Query::Percentile(p));
    assert_eq!(
        [p(0.0), p(0.5), p(0.95), p(0.99), p(1.0)],
        [Some(1.0), Some(50.0), Some(95.0), Some(99.0), Some(100.0)]
    );
    assert_eq!(
        m.query(WINDOW_MS, &series("t"), Query::Percentile(0.5)),
        None,
        "no samples, no percentile"
    );
    let m = metrics(&[(0, "t:5|ms"), (0, "t:9|ms"), (0, "t:7|ms")]);
    assert_eq!(m.query(1, &series("t"), Query::Percentile(0.5)), Some(7.0));
}

#[test]
fn metrics_memory_has_a_limit() {
    let mut m = Aggregator::new(3);
    for line in [
        "a:1|c", "a:1|g", "a:1|ms", "b:1|c", "b:1|g", "a:1|c", "a:5|g",
    ] {
        m.record(0, parse_line(line).unwrap());
    }
    assert_eq!(m.dropped, 2, "only the two samples of b are too much");
    assert_eq!(
        m.query(0, &series("a"), Query::Gauge),
        Some(5.0),
        "known series go on"
    );
    assert_eq!(m.query(0, &series("b"), Query::Rate), None);
}

#[test]
fn metrics_render_like_prometheus() {
    let m = metrics(&[
        (0, "checkout:80|ms"),
        (0, "checkout:120|ms"),
        (0, "queue:42|g"),
        (0, "orders:2|c|#shop:berlin"),
        (0, "orders:1|c"),
        (0, "orders:1|c|#shop:berlin"),
        (0, "path:1|g|#file:C:\\a\"b"),
    ]);
    let want = r#"# TYPE orders_total counter
orders_total 1
orders_total{shop="berlin"} 3
# TYPE path gauge
path{file="C:\\a\"b"} 1
# TYPE queue gauge
queue 42
# TYPE checkout_seconds summary
checkout_seconds{quantile="0.5"} 0.08
checkout_seconds{quantile="0.95"} 0.12
checkout_seconds_sum 0.2
checkout_seconds_count 2
"#;
    assert_eq!(m.render(1), want);
    let later = m.render(WINDOW_MS);
    assert!(
        !later.contains("quantile") && later.contains("checkout_seconds_count 2"),
        "totals stay for ever, quantiles only for a minute:\n{later}"
    );
}

fn rule(for_ms: i64) -> Rule {
    Rule {
        name: "queue is full".into(),
        series: series("queue"),
        query: Query::Gauge,
        above: 100.0,
        for_ms,
    }
}

/// Checks the rule at 0 s, 10 s, 20 s, ... with these values.
fn events(for_ms: i64, values: &[f64]) -> Vec<(i64, Event)> {
    let mut alerts = Alerts::new(vec![rule(for_ms)]);
    let mut m = Aggregator::new(10);
    let mut out = vec![];
    for (i, value) in values.iter().enumerate() {
        let now = i as i64 * 10_000;
        m.record(
            now,
            Sample {
                series: series("queue"),
                kind: Kind::Gauge(*value),
            },
        );
        out.extend(
            alerts
                .check(now, &m)
                .into_iter()
                .map(|event| (now / 1000, event)),
        );
    }
    out
}

fn firing(value: f64) -> Event {
    Event::Firing {
        rule: "queue is full".into(),
        value,
    }
}

fn resolved() -> Event {
    Event::Resolved {
        rule: "queue is full".into(),
    }
}

#[test]
fn alerts_fire_once_and_resolve_once() {
    let got = events(
        20_000,
        &[50.0, 101.0, 150.0, 200.0, 300.0, 300.0, 100.0, 50.0],
    );
    assert_eq!(got, [(30, firing(200.0)), (60, resolved())]);
    assert_eq!(events(0, &[500.0, 500.0]), [(0, firing(500.0))]);
}

#[test]
fn alerts_ignore_short_peaks() {
    assert_eq!(
        events(20_000, &[500.0, 500.0, 1.0, 500.0, 500.0, 1.0]),
        [],
        "the time starts again after each break"
    );
    let again = events(0, &[500.0, 1.0, 600.0]);
    assert_eq!(
        again,
        [(0, firing(500.0)), (10, resolved()), (20, firing(600.0))]
    );
}

#[test]
fn alerts_without_a_value_are_quiet() {
    let slow = Rule {
        series: series("t"),
        query: Query::Percentile(0.95),
        ..rule(0)
    };
    let mut alerts = Alerts::new(vec![rule(0), slow]);
    assert_eq!(alerts.check(0, &Aggregator::new(10)), []);
    let m = metrics(&[(0, "t:900|ms")]);
    assert_eq!(alerts.check(1, &m), [firing(900.0)]);
    assert_eq!(alerts.check(WINDOW_MS, &m), [resolved()]);
}

#[test]
fn agent_survives_bad_packets() {
    let mut agent = Agent::new(10, vec![rule(0)]);
    agent.packet(0, b"queue:150|g\nnonsense\n\n\xFF\xFE:1|c\norders:1|c\r\n");
    assert_eq!(
        agent.bad_lines, 2,
        "one line of nonsense and one that isn't UTF-8"
    );
    assert_eq!(agent.check_alerts(0), [firing(150.0)]);
    let text = agent.metrics.render(0);
    assert!(
        text.contains("orders_total 1"),
        "a bad line must not spoil the good ones: {text}"
    );
}

#[tokio::test]
async fn serve_receives_packets_until_it_is_stopped() {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let addr = socket.local_addr().unwrap();
    let agent = Arc::new(Mutex::new(Agent::new(10, vec![])));
    let stop = CancellationToken::new();
    let task = tokio::spawn(serve(socket, agent.clone(), Arc::new(|| 0), stop.clone()));
    let client = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let big = "a:1|c\n".repeat(1000);
    // UDP may lose packets, so send again until one has arrived.
    while agent
        .lock()
        .unwrap()
        .metrics
        .query(0, &series("a"), Query::Rate)
        .is_none()
    {
        assert!(!task.is_finished(), "serve has ended without a signal");
        client.send_to(big.as_bytes(), addr).await.unwrap();
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(
        agent.lock().unwrap().bad_lines,
        0,
        "the packet has 6000 bytes and must not be cut"
    );
    stop.cancel();
    task.await.unwrap();
}
