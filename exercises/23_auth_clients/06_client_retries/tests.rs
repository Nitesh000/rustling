use std::time::{Duration, Instant};

use client_retries::{RetryPolicy, may_repeat, send};
use reqwest::{Client, Method, Request};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

const QUICK: RetryPolicy = RetryPolicy {
    attempts: 3,
    base: Duration::from_millis(1),
    max_delay: Duration::from_millis(5),
};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn the_delay_doubles_up_to_a_limit() {
    let policy = RetryPolicy { attempts: 9, base: ms(100), max_delay: ms(1000) };
    let delays: Vec<_> = (1..=6).map(|attempt| policy.delay(attempt, 1.0, None)).collect();
    assert_eq!(
        delays,
        [ms(100), ms(200), ms(400), ms(800), ms(1000), ms(1000)],
        "without luck (random = 1.0)"
    );
    assert_eq!(
        policy.delay(u32::MAX, 1.0, None),
        ms(1000),
        "a very high attempt must not overflow"
    );
}

#[test]
fn the_delay_is_spread_by_chance() {
    let policy = RetryPolicy { attempts: 9, base: ms(100), max_delay: ms(1000) };
    assert_eq!(policy.delay(3, 0.5, None), ms(200), "half of 400 ms");
    assert_eq!(policy.delay(9, 0.5, None), ms(500), "first the limit, then the chance");
    assert_eq!(policy.delay(1, 0.0, None), ms(0));
}

#[test]
fn the_server_knows_best() {
    let policy = RetryPolicy { attempts: 9, base: ms(100), max_delay: ms(1000) };
    assert_eq!(
        policy.delay(1, 0.0, Some(ms(3000))),
        ms(3000),
        "coming back earlier than told is pointless"
    );
    assert_eq!(
        policy.delay(3, 1.0, Some(ms(50))),
        ms(400),
        "retry-after is the least, not the most"
    );
}

fn request(method: Method, server: &str) -> Request {
    Request::new(method, server.parse().unwrap())
}

#[test]
fn only_some_requests_may_arrive_twice() {
    let at = "http://localhost/pay";
    for method in [Method::GET, Method::HEAD, Method::PUT, Method::DELETE] {
        assert!(may_repeat(&request(method.clone(), at)), "{method}");
    }
    for method in [Method::POST, Method::PATCH] {
        let mut request = request(method.clone(), at);
        assert!(!may_repeat(&request), "{method} could pay twice");
        request.headers_mut().insert("idempotency-key", "order-7".parse().unwrap());
        assert!(may_repeat(&request), "{method} with an idempotency-key");
    }
}

/// Gives `bad` to the first `times` requests, and 200 "done" after that.
async fn server(bad: ResponseTemplate, times: u64) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(any()).respond_with(bad).up_to_n_times(times).mount(&server).await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_string("done"))
        .mount(&server)
        .await;
    server
}

async fn count(server: &MockServer) -> usize {
    server.received_requests().await.unwrap().len()
}

#[tokio::test]
async fn short_problems_are_survived() {
    for status in [429, 502, 503, 504] {
        let server = server(ResponseTemplate::new(status), 2).await;
        let answer =
            send(&Client::new(), request(Method::GET, &server.uri()), &QUICK).await.unwrap();
        assert_eq!(
            answer.status(),
            200,
            "two times {status}, then it works: 3 attempts are enough"
        );
        assert_eq!(count(&server).await, 3);
    }
}

#[tokio::test]
async fn it_gives_up_and_shows_the_last_answer() {
    let server = server(ResponseTemplate::new(503).set_body_string("closed"), 99).await;
    let answer = send(&Client::new(), request(Method::GET, &server.uri()), &QUICK).await.unwrap();
    assert_eq!((answer.status().as_u16(), answer.text().await.unwrap().as_str()), (503, "closed"));
    assert_eq!(count(&server).await, 3, "attempts: 3 means three requests in total");
}

#[tokio::test]
async fn hopeless_requests_are_sent_once() {
    for status in [400, 401, 404, 409, 422, 500, 501] {
        let server = server(ResponseTemplate::new(status), 1).await;
        let answer =
            send(&Client::new(), request(Method::GET, &server.uri()), &QUICK).await.unwrap();
        assert_eq!(
            (answer.status().as_u16(), count(&server).await),
            (status, 1),
            "{status} is not on the list"
        );
    }
}

#[tokio::test]
async fn a_payment_is_not_repeated_without_a_key() {
    let server = server(ResponseTemplate::new(503), 1).await;
    let answer = send(&Client::new(), request(Method::POST, &server.uri()), &QUICK).await.unwrap();
    assert_eq!(
        (answer.status().as_u16(), count(&server).await),
        (503, 1),
        "a POST might have worked already"
    );
}

#[tokio::test]
async fn a_payment_with_a_key_is_repeated_unchanged() {
    let server = server(ResponseTemplate::new(503), 1).await;
    let mut pay = request(Method::POST, &server.uri());
    pay.headers_mut().insert("idempotency-key", "order-7".parse().unwrap());
    *pay.body_mut() = Some("100 euros".into());
    assert_eq!(send(&Client::new(), pay, &QUICK).await.unwrap().status(), 200);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for request in requests {
        assert_eq!(request.body, b"100 euros");
        assert_eq!(request.headers["idempotency-key"], "order-7", "all copies need the same key");
    }
}

#[tokio::test]
async fn no_answer_is_a_reason_to_try_again() {
    let server = server(ResponseTemplate::new(200).set_delay(Duration::from_secs(60)), 1).await;
    let client = Client::builder().timeout(Duration::from_secs(1)).build().unwrap();
    let answer = send(&client, request(Method::GET, &server.uri()), &QUICK).await;
    assert_eq!(answer.expect("the second attempt works").status(), 200);
}

#[tokio::test]
async fn retry_after_is_respected() {
    let server = server(ResponseTemplate::new(429).insert_header("retry-after", "1"), 1).await;
    let start = Instant::now();
    assert_eq!(
        send(&Client::new(), request(Method::GET, &server.uri()), &QUICK).await.unwrap().status(),
        200
    );
    assert!(
        start.elapsed() >= Duration::from_secs(1),
        "the server asked for a second, we came after {:?}",
        start.elapsed()
    );
}
