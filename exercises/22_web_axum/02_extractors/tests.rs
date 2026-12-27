use axum::body::Body;
use axum::http::Request;
use extractors::app;
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn send(request: Request<Body>) -> (u16, String) {
    let response = app().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

async fn get(uri: &str) -> (u16, String) {
    send(Request::get(uri).body(Body::empty()).unwrap()).await
}

async fn order(content_type: &str, body: &str) -> (u16, String) {
    let request = Request::post("/customers/42/orders")
        .header("content-type", content_type)
        .header("accept-language", "de")
        .body(Body::from(body.to_string()))
        .unwrap();
    send(request).await
}

#[tokio::test]
async fn an_order_uses_path_headers_and_body() {
    let (status, text) = order("application/json", r#"{"item": "tea", "count": 3}"#).await;
    assert_eq!((status, text.as_str()), (201, "customer 42: 3 x tea [de]"));
}

#[tokio::test]
async fn bad_bodies_never_reach_the_handler() {
    assert_eq!(order("application/json", "{oops").await.0, 400, "broken JSON is a 400");
    assert_eq!(
        order("application/json", r#"{"item": "tea"}"#).await.0,
        422,
        "JSON with a missing field is a 422"
    );
    assert_eq!(
        order("text/plain", r#"{"item": "tea", "count": 3}"#).await.0,
        415,
        "Json wants the content type"
    );
}

#[tokio::test]
async fn paging_has_defaults() {
    assert_eq!(get("/orders?page=3&per_page=50").await, (200, "page 3, 50 per page".into()));
    assert_eq!(get("/orders").await, (200, "page 1, 20 per page".into()), "without a query");
    assert_eq!(
        get("/orders?page=2").await,
        (200, "page 2, 20 per page".into()),
        "only the page given"
    );
    assert_eq!(
        get("/orders?per_page=5").await,
        (200, "page 1, 5 per page".into()),
        "only per_page given"
    );
}

#[tokio::test]
async fn nonsense_in_the_query_is_still_an_error() {
    assert_eq!(
        get("/orders?page=two").await.0,
        400,
        "a default is for a missing value, not for a wrong one"
    );
}
