use axum::body::Body;
use axum::http::{Request, Response};
use http_body_util::BodyExt;
use json_api::app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn post(body: Value) -> Response<Body> {
    let request = Request::post("/users")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    app().oneshot(request).await.unwrap()
}

fn ada() -> Value {
    json!({ "displayName": "Ada", "email": "ada@example.com", "password": "correct horse" })
}

async fn body(response: Response<Body>) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| panic!("the body is not JSON: {}", String::from_utf8_lossy(&bytes)))
}

#[tokio::test]
async fn creating_answers_201_and_says_where() {
    let response = post(ada()).await;
    assert_eq!(response.status(), 201, "201 Created tells a client more than 200 OK");
    let location = response.headers().get("location").map(|v| v.to_str().unwrap().to_string());
    assert_eq!(
        location.as_deref(),
        Some("/users/7"),
        "the Location header says where the new user lives"
    );
}

#[tokio::test]
async fn the_answer_has_exactly_the_public_fields() {
    assert_eq!(
        body(post(ada()).await).await,
        json!({ "id": 7, "displayName": "Ada", "email": "ada@example.com" }),
        "only id, displayName and email are public"
    );
}

#[tokio::test]
async fn nobody_makes_themselves_an_admin() {
    for extra in ["isAdmin", "is_admin", "id"] {
        let mut user = ada();
        user[extra] = json!(1);
        assert_eq!(post(user).await.status(), 422, "a client may not send {extra:?}");
    }
}

#[tokio::test]
async fn every_field_is_needed() {
    for field in ["displayName", "email", "password"] {
        let mut user = ada();
        user.as_object_mut().unwrap().remove(field);
        assert_eq!(post(user).await.status(), 422, "without {field:?}");
    }
}
