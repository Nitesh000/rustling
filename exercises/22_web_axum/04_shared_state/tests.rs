use axum::Router;
use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use shared_state::app;
use tokio::task::JoinSet;
use tower::ServiceExt;

async fn send(app: &Router, method: &str, uri: &str) -> (u16, String) {
    let request = Request::builder().method(method).uri(uri).body(Body::empty()).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

async fn seats(app: &Router) -> Value {
    serde_json::from_str(&send(app, "GET", "/seats").await.1).expect("GET /seats answers JSON")
}

#[tokio::test]
async fn a_booking_is_remembered() {
    let app = app("Hamlet", 3);
    assert_eq!(send(&app, "GET", "/").await, (200, "Hamlet".into()));
    assert_eq!(send(&app, "POST", "/book/Ada").await, (201, "one ticket for Ada".into()));
    assert_eq!(
        seats(&app).await,
        json!({ "free": 2, "sold_to": ["Ada"] }),
        "the next request must see Ada's ticket"
    );
}

#[tokio::test]
async fn a_full_house_says_so() {
    let app = app("Hamlet", 1);
    assert_eq!(send(&app, "POST", "/book/Ada").await.0, 201);
    assert_eq!(
        send(&app, "POST", "/book/Bob").await,
        (409, "sold out".into()),
        "there was only one seat"
    );
    assert_eq!(seats(&app).await, json!({ "free": 0, "sold_to": ["Ada"] }));
}

#[tokio::test]
async fn two_shops_do_not_share_their_seats() {
    let (one, two) = (app("Hamlet", 5), app("Macbeth", 5));
    send(&one, "POST", "/book/Ada").await;
    assert_eq!(seats(&two).await["free"], 5, "a `static` would mix up the shops (and the tests)");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rush_sells_every_seat_once() {
    let app = app("Hamlet", 50);
    let mut buyers = JoinSet::new();
    for i in 0..400 {
        let app = app.clone();
        buyers.spawn(async move { send(&app, "POST", &format!("/book/guest{i}")).await.0 });
    }
    let answers = buyers.join_all().await;
    assert_eq!(
        answers.iter().filter(|&&s| s == 201).count(),
        50,
        "50 seats, so exactly 50 tickets"
    );
    assert_eq!(
        answers.iter().filter(|&&s| s == 409).count(),
        350,
        "everybody else hears that it is sold out"
    );
    assert_eq!(seats(&app).await["free"], 0);
}
