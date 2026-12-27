use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use request_validation::app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn book(body: &str) -> (u16, String) {
    let request = Request::post("/bookings")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// A good booking with one field changed.
async fn with(field: &str, value: Value) -> (u16, String) {
    let mut booking = json!({"email": "ada@example.com", "name": "Ada", "seats": 2});
    booking[field] = value;
    book(&booking.to_string()).await
}

#[track_caller]
fn assert_problem((status, text): (u16, String), errors: Value) {
    assert_eq!(status, 422, "the answer was {text:?}");
    let json: Value =
        serde_json::from_str(&text).unwrap_or_else(|_| panic!("the answer is not JSON: {text:?}"));
    assert_eq!(json, json!({ "errors": errors }));
}

#[tokio::test]
async fn good_bookings_pass() {
    assert_eq!(with("name", json!("Ada")).await, (200, "2 seats for Ada".into()));
    assert_eq!(
        with("name", json!("é".repeat(60))).await.0,
        200,
        "60 characters, even if they are 120 bytes"
    );
    assert_eq!(with("seats", json!(1)).await.0, 200);
    assert_eq!(with("seats", json!(8)).await.0, 200);
    assert_eq!(with("code", json!("TRAIN-0042")).await.0, 200);
    assert_eq!(with("code", Value::Null).await.0, 200, "a voucher is optional");
}

#[tokio::test]
async fn each_rule_has_its_message() {
    assert_problem(
        with("email", json!("hello")).await,
        json!({"email": ["is not an email address"]}),
    );
    for name in [String::new(), "x".repeat(61)] {
        assert_problem(
            with("name", json!(name)).await,
            json!({"name": ["needs 1 to 60 characters"]}),
        );
    }
    for seats in [0, 9] {
        assert_problem(with("seats", json!(seats)).await, json!({"seats": ["must be 1 to 8"]}));
    }
    for code in [
        "",
        "TRAIN-",
        "TRAIN-123",
        "TRAIN-12345",
        "TRAIN-+123",
        "TRAIN-12a4",
        "train-1234",
        "xTRAIN-1234",
    ] {
        assert_problem(with("code", json!(code)).await, json!({"code": ["is not a voucher"]}));
    }
}

#[tokio::test]
async fn all_problems_come_at_once() {
    let all = r#"{"email": "", "name": "", "seats": 0, "code": "FREE"}"#;
    assert_problem(
        book(all).await,
        json!({
            "email": ["is not an email address"],
            "name": ["needs 1 to 60 characters"],
            "seats": ["must be 1 to 8"],
            "code": ["is not a voucher"],
        }),
    );
}

#[tokio::test]
async fn bad_json_gets_the_answer_of_axum() {
    assert_eq!(book("{oops").await.0, 400);
    let (status, text) = book(r#"{"email": "ada@example.com"}"#).await;
    assert_eq!(status, 422);
    assert!(
        text.contains("name"),
        "the text of JsonRejection names the missing field, got {text:?}"
    );
}
