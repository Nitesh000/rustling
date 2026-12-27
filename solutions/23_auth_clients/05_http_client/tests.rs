// http_client: A stand-in for the other server (one possible solution)

use std::time::Duration;

use http_client::{Warehouse, WarehouseError};
use serde_json::json;
use wiremock::matchers::{bearer_token, body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> Warehouse {
    Warehouse::new(&server.uri(), "secret", Duration::from_secs(5))
}

/// A server that gives the same answer to every request.
async fn always(answer: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any()).respond_with(answer).mount(&server).await;
    server
}

#[tokio::test]
async fn stock_reads_the_quantity() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/stock/tea"))
        .and(bearer_token("secret")) // without a token this mock doesn't match
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"quantity": 5})))
        .mount(&server)
        .await;
    assert_eq!(client(&server).stock("tea").await.unwrap(), Some(5));
}

#[tokio::test]
async fn special_characters_stay_in_one_part_of_the_path() {
    let server = always(ResponseTemplate::new(200).set_body_json(json!({"quantity": 1}))).await;
    client(&server).stock("tea/green?1").await.unwrap();
    // Looking at what arrived is clearer here than a matcher.
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.path(), "/stock/tea%2Fgreen%3F1");
}

#[tokio::test]
async fn unknown_articles_are_none_and_broken_servers_are_not() {
    let server = always(ResponseTemplate::new(404)).await;
    assert_eq!(client(&server).stock("nope").await.unwrap(), None);

    let server = always(ResponseTemplate::new(500)).await;
    let answer = client(&server).stock("tea").await;
    assert!(matches!(answer, Err(WarehouseError::Status(500))), "{answer:?}");
}

#[tokio::test]
async fn reserve_sends_what_we_want() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/reservations"))
        .and(bearer_token("secret"))
        .and(body_json(json!({"sku": "tea", "count": 2})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": "r-7"})))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(client(&server).reserve("tea", 2).await.unwrap(), "r-7");
}

#[tokio::test]
async fn reserve_tells_the_kinds_of_failure_apart() {
    let server = always(ResponseTemplate::new(409)).await;
    let answer = client(&server).reserve("tea", 2).await;
    assert!(matches!(answer, Err(WarehouseError::OutOfStock)), "{answer:?}");

    // The body looks like a success, but the status counts.
    let server = always(ResponseTemplate::new(503).set_body_json(json!({"id": "r-7"}))).await;
    let answer = client(&server).reserve("tea", 2).await;
    assert!(matches!(answer, Err(WarehouseError::Status(503))), "{answer:?}");
}

#[tokio::test]
async fn a_slow_server_is_an_error() {
    let slow = ResponseTemplate::new(200)
        .set_body_json(json!({"quantity": 5}))
        .set_delay(Duration::from_secs(5));
    let server = always(slow).await;
    let warehouse = Warehouse::new(&server.uri(), "secret", Duration::from_millis(100));
    let answer = warehouse.stock("tea").await;
    assert!(matches!(&answer, Err(WarehouseError::Http(e)) if e.is_timeout()), "{answer:?}");
}
