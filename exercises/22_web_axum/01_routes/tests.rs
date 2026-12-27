use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use routes::app;
use tower::ServiceExt;

/// A `Router` is a function from request to response, so no port is needed.
async fn send(method: &str, uri: &str, body: &str) -> (u16, String) {
    let request =
        Request::builder().method(method).uri(uri).body(Body::from(body.to_string())).unwrap();
    let response = app().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn health_answers() {
    assert_eq!(send("GET", "/health", "").await, (200, "ok".into()));
}

#[tokio::test]
async fn books_can_be_listed_and_added_at_the_same_path() {
    assert_eq!(
        send("GET", "/api/v1/books", "").await,
        (200, "Dune, Emma".into()),
        "GET /api/v1/books"
    );
    assert_eq!(
        send("POST", "/api/v1/books", "Ulysses").await,
        (201, "added Ulysses".into()),
        "POST /api/v1/books"
    );
}

#[tokio::test]
async fn one_book_is_found_by_its_number() {
    assert_eq!(
        send("GET", "/api/v1/books/7", "").await,
        (200, "book 7".into()),
        "GET /api/v1/books/7"
    );
    let (status, _) = send("GET", "/api/v1/books/abc", "").await;
    assert_eq!(status, 400, "`abc` is not a number: Path<u32> answers 400 by itself");
}

#[tokio::test]
async fn a_known_path_with_a_wrong_method_is_405() {
    let (status, _) = send("DELETE", "/api/v1/books", "").await;
    assert_eq!(status, 405, "the path exists, only the method doesn't: that is 405, not 404");
}

#[tokio::test]
async fn files_may_have_slashes_in_their_path() {
    assert_eq!(send("GET", "/files/img/logo.svg", "").await, (200, "file img/logo.svg".into()));
}

#[tokio::test]
async fn everything_else_gets_our_own_404() {
    assert_eq!(send("GET", "/nope", "").await, (404, "nothing at /nope".into()));
    let (status, body) = send("GET", "/api/v1/nope", "").await;
    assert_eq!(status, 404);
    assert!(
        body.starts_with("nothing at"),
        "the fallback should also answer below /api/v1, got {body:?}"
    );
    let (status, _) = send("GET", "/books", "").await;
    assert_eq!(status, 404, "books live below /api/v1 only");
}
