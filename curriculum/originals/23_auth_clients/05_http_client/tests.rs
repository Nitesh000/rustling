// http_client: A stand-in for the other server
//
// http_client.rs talks to a warehouse over HTTP. How do you test that without
// a warehouse? The crate `wiremock` starts a small server on your machine, and
// you tell it what to expect and what to answer:
//
//     Mock::given(method("POST"))               // only requests like this
//         .and(path("/orders"))
//         .and(bearer_token("secret"))
//         .and(body_json(json!({"item": "tea"})))
//         .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": "7"})))
//         .expect(1)                            // exactly one, or the test fails
//         .mount(&server)
//         .await;
//
// A request that no mock wants gets a 404. `ResponseTemplate::new(200)` can
// also be slow: `.set_delay(Duration::from_secs(5))`.
//
// The good answer is the easy half. Most failures at work are in the other
// half: the server is slow, answers 500, or gets data it doesn't understand.
//
// YOUR TASK: read http_client.rs, which is correct. We have versions of it with
// a bug in each. Write tests that pass on the correct code and fail on every
// bug.
//
// Check it:  cargo run -- check http_client
// Stuck?     cargo run -- hint http_client

use std::time::Duration;

use http_client::Warehouse;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn stock_reads_the_quantity() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/stock/tea"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"quantity": 5})))
        .mount(&server)
        .await;

    let warehouse = Warehouse::new(&server.uri(), "secret", Duration::from_secs(5));
    assert_eq!(warehouse.stock("tea").await.unwrap(), Some(5));
}

// TODO: more tests
