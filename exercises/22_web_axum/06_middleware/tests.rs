use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use middleware::app;
use tower::ServiceExt;

async fn send(method: &str, uri: &str, token: Option<&str>) -> (u16, String) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let response = app().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn public_routes_need_no_token() {
    assert_eq!(
        send("GET", "/health", None).await,
        (200, "ok".into()),
        "load balancers have no token"
    );
    assert_eq!(send("POST", "/login", None).await.0, 200, "nobody has a token before the login");
}

#[tokio::test]
async fn private_routes_refuse_strangers() {
    for path in ["/me", "/admin/report", "/admin/users"] {
        assert_eq!(send("GET", path, None).await.0, 401, "GET {path} without a token");
        assert_eq!(send("GET", path, Some("wrong")).await.0, 401, "GET {path} with a wrong token");
    }
}

#[tokio::test]
async fn private_routes_know_the_user() {
    assert_eq!(send("GET", "/me", Some("token-of-ada")).await, (200, "Ada".into()));
    assert_eq!(send("GET", "/me", Some("token-of-bob")).await, (200, "Bob".into()));
    assert_eq!(
        send("GET", "/admin/report", Some("token-of-ada")).await,
        (200, "income: 1000000".into())
    );
}

#[tokio::test]
async fn unknown_paths_are_404_for_everybody() {
    assert_eq!(send("GET", "/helth", None).await.0, 404, "a typo is not a missing token");
    assert_eq!(send("GET", "/helth", Some("token-of-ada")).await.0, 404);
}
