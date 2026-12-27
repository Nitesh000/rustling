use std::io::Write;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use spans::{handle, login};
use tracing::subscriber::DefaultGuard;

#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Buffer {
    /// Collects the events of this thread until the guard is dropped.
    fn start() -> (Buffer, DefaultGuard) {
        let buffer = Buffer::default();
        let writer = buffer.clone();
        let subscriber = tracing_subscriber::fmt().json().with_writer(move || writer.clone()).finish();
        (buffer, tracing::subscriber::set_default(subscriber))
    }

    fn events(&self) -> Vec<Value> {
        let text = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }
}

fn message(event: &Value) -> &str {
    event["fields"]["message"].as_str().unwrap()
}

#[tokio::test]
async fn one_request_alone() {
    let (log, _guard) = Buffer::start();
    handle(7).await;
    let events = log.events();
    let messages: Vec<_> = events.iter().map(message).collect();
    assert_eq!(messages, ["started", "page loaded", "audit written", "finished"]);
    for e in &events {
        assert_eq!(
            e["spans"],
            json!([{"name": "request", "request_id": 7}]),
            "the spans of {:?}. A spawned task starts outside of all spans",
            message(e)
        );
    }
}

#[tokio::test]
async fn requests_do_not_mix() {
    let (log, _guard) = Buffer::start();
    tokio::join!(handle(1), handle(2), handle(3));
    let events = log.events();
    assert_eq!(events.len(), 12);
    for id in 1..=3 {
        let mine: Vec<_> = events
            .iter()
            .filter(|e| e["spans"] == json!([{"name": "request", "request_id": id}]))
            .map(message)
            .collect();
        assert_eq!(
            mine,
            ["started", "page loaded", "audit written", "finished"],
            "the events of request {id}, while three requests run at the same time"
        );
    }
}

#[tokio::test]
async fn nothing_leaks_out_of_a_request() {
    let (log, _guard) = Buffer::start();
    tokio::join!(handle(1), async { tracing::info!("a neighbour") });
    let events = log.events();
    let neighbour = events.iter().find(|e| message(e) == "a neighbour").unwrap();
    assert!(
        neighbour["spans"].as_array().is_none_or(Vec::is_empty),
        "other code that runs during an .await of the request got its span: {neighbour}"
    );
}

#[test]
fn passwords_stay_out_of_the_log() {
    let (log, _guard) = Buffer::start();
    assert!(login("ada", "correct horse battery"));
    let events = log.events();
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0]["span"],
        json!({"name": "login", "user": "ada"}),
        "the span has the user, and nothing else"
    );
}
