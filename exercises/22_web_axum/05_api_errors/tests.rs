use std::io::Write;
use std::sync::{Arc, Mutex};

use api_errors::app;
use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn transfer(body: &str) -> (u16, String) {
    let request = Request::post("/transfers")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

async fn error(body: &str) -> (u16, Value) {
    let (status, text) = transfer(body).await;
    let json = serde_json::from_str(&text)
        .unwrap_or_else(|_| panic!("every error is JSON, but got {text:?}"));
    (status, json)
}

#[tokio::test]
async fn success_is_unchanged() {
    assert_eq!(transfer(r#"{"from": 1, "amount": 100}"#).await, (200, "sent 100".into()));
}

#[tokio::test]
async fn the_caller_learns_what_they_did_wrong() {
    assert_eq!(
        error(r#"{"from": 9, "amount": 1}"#).await,
        (404, json!({"error": {"code": "account_not_found", "message": "no account 9"}}))
    );
    assert_eq!(
        error(r#"{"from": 2, "amount": 6}"#).await,
        (409, json!({"error": {"code": "too_little_money", "message": "account 2 has only 5"}}))
    );
}

#[tokio::test]
async fn bad_bodies_use_the_same_format() {
    let (status, json) = error("{oops").await;
    assert_eq!((status, &json["error"]["code"]), (400, &json!("bad_body")), "broken JSON");
    let (status, json) = error(r#"{"from": 1}"#).await;
    assert_eq!((status, &json["error"]["code"]), (422, &json!("bad_body")), "a missing field");
    let message = json["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains("amount"), "body_text() names the missing field, got {message:?}");
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);
impl Write for Log {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn internal_details_go_to_the_log_and_nowhere_else() {
    let log = Log::default();
    let writer = log.clone();
    let subscriber =
        tracing_subscriber::fmt().with_ansi(false).with_writer(move || writer.clone()).finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let (status, json) = error(r#"{"from": 13, "amount": 1}"#).await;
    assert_eq!(status, 500);
    assert_eq!(
        json,
        json!({"error": {"code": "internal", "message": "something went wrong on our side"}}),
        "a client must not learn about our database"
    );
    let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    assert!(
        log.contains("10.0.3.7") && log.contains("ERROR"),
        "whoever is on call needs the details, log: {log:?}"
    );
}
