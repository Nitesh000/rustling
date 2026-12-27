use axum::Router;
use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use notes_api::app;
use serde_json::{Value, json};
use tokio::task::JoinSet;
use tower::ServiceExt;

/// The status, the body (Null if empty) and the Location header.
async fn raw(app: &Router, method: &str, uri: &str, body: String) -> (u16, Value, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let location =
        response.headers().get("location").map_or("", |v| v.to_str().unwrap()).to_string();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = match bytes.is_empty() {
        true => Value::Null,
        false => serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            panic!("{method} {uri} is not JSON: {}", String::from_utf8_lossy(&bytes))
        }),
    };
    (status, json, location)
}

async fn send(app: &Router, method: &str, uri: &str, body: Value) -> (u16, Value) {
    let (status, json, _) = raw(app, method, uri, body.to_string()).await;
    (status, json)
}

async fn get(app: &Router, uri: &str) -> (u16, Value) {
    let (status, json, _) = raw(app, "GET", uri, String::new()).await;
    (status, json)
}

#[tokio::test]
async fn create_and_read() {
    let app = app();
    let body = json!({"title": "  Milk ", "text": "2 liters"}).to_string();
    let (status, note, location) = raw(&app, "POST", "/notes", body).await;
    let expected = json!({"id": 1, "title": "Milk", "text": "2 liters", "version": 1});
    assert_eq!(
        (status, &note, location.as_str()),
        (201, &expected, "/notes/1"),
        "the title is trimmed"
    );
    assert_eq!(get(&app, "/notes/1").await, (200, expected));

    let (_, note) = send(&app, "POST", "/notes", json!({"title": "Eggs"})).await;
    assert_eq!(
        note,
        json!({"id": 2, "title": "Eggs", "text": "", "version": 1}),
        "text may be missing"
    );
}

#[tokio::test]
async fn titles_are_checked() {
    let app = app();
    let bad = json!({"error": "invalid_title"});
    for title in ["", "   ", &"x".repeat(81)] {
        assert_eq!(
            send(&app, "POST", "/notes", json!({ "title": title })).await,
            (422, bad.clone()),
            "{title:?}"
        );
    }
    let (status, _) = send(&app, "POST", "/notes", json!({"title": "é".repeat(80)})).await;
    assert_eq!(status, 201, "80 characters are fine, even if they are 160 bytes");
    assert_eq!(
        send(&app, "PATCH", "/notes/1", json!({"version": 1, "title": " "})).await,
        (422, bad)
    );
    assert_eq!(get(&app, "/notes/1").await.1["version"], 1, "a refused change changes nothing");
}

#[tokio::test]
async fn patch_changes_only_what_is_given() {
    let app = app();
    send(&app, "POST", "/notes", json!({"title": "Milk", "text": "2 liters"})).await;
    let (status, note) =
        send(&app, "PATCH", "/notes/1", json!({"version": 1, "text": "3 liters"})).await;
    let expected = json!({"id": 1, "title": "Milk", "text": "3 liters", "version": 2});
    assert_eq!((status, &note), (200, &expected));
    let (_, note) =
        send(&app, "PATCH", "/notes/1", json!({"version": 2, "title": " Oat milk "})).await;
    assert_eq!(note, json!({"id": 1, "title": "Oat milk", "text": "3 liters", "version": 3}));
}

#[tokio::test]
async fn an_old_version_is_a_conflict() {
    let app = app();
    send(&app, "POST", "/notes", json!({"title": "Plan"})).await;
    assert_eq!(
        send(&app, "PATCH", "/notes/1", json!({"version": 1, "text": "by Ada"})).await.0,
        200
    );
    let bob = send(&app, "PATCH", "/notes/1", json!({"version": 1, "text": "by Bob"})).await;
    assert_eq!(bob, (409, json!({"error": "conflict"})), "Bob has not seen Ada's text");
    assert_eq!(get(&app, "/notes/1").await.1["text"], "by Ada", "Ada's text must survive");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn of_many_savers_with_the_same_version_one_wins() {
    let app = app();
    send(&app, "POST", "/notes", json!({"title": "Plan"})).await;
    let mut savers = JoinSet::new();
    for i in 0..100 {
        let app = app.clone();
        savers.spawn(async move {
            send(&app, "PATCH", "/notes/1", json!({"version": 1, "text": i.to_string()})).await.0
        });
    }
    let answers = savers.join_all().await;
    assert_eq!(
        answers.iter().filter(|&&s| s == 200).count(),
        1,
        "compare and save must happen under one lock"
    );
    assert_eq!(get(&app, "/notes/1").await.1["version"], 2);
}

#[tokio::test]
async fn deleted_notes_are_gone_and_their_ids_too() {
    let app = app();
    send(&app, "POST", "/notes", json!({"title": "Milk"})).await;
    assert_eq!(get(&app, "/notes/1").await.0, 200);
    let (status, body, _) = raw(&app, "DELETE", "/notes/1", String::new()).await;
    assert_eq!((status, body), (204, Value::Null));
    let gone = (404, json!({"error": "not_found"}));
    assert_eq!(get(&app, "/notes/1").await, gone);
    assert_eq!(send(&app, "DELETE", "/notes/1", Value::Null).await, gone, "deleting twice");
    assert_eq!(send(&app, "PATCH", "/notes/1", json!({"version": 1})).await, gone);
    let (_, note) = send(&app, "POST", "/notes", json!({"title": "Eggs"})).await;
    assert_eq!(note["id"], 2, "an old link to /notes/1 must never show another note");
}

fn ids(page: &Value) -> Vec<u64> {
    page["notes"]
        .as_array()
        .expect("a list `notes`")
        .iter()
        .map(|n| n["id"].as_u64().unwrap())
        .collect()
}

#[tokio::test]
async fn lists_come_in_pages() {
    let app = app();
    assert_eq!(
        get(&app, "/notes").await,
        (200, json!({"notes": [], "next": null})),
        "no notes yet"
    );
    for i in 1..=120 {
        send(&app, "POST", "/notes", json!({"title": format!("note {i}")})).await;
    }
    send(&app, "DELETE", "/notes/2", Value::Null).await;

    let (_, page) = get(&app, "/notes?limit=3").await;
    assert_eq!((ids(&page), &page["next"]), (vec![1, 3, 4], &json!(4)));
    let (_, page) = get(&app, "/notes?limit=3&after=4").await;
    assert_eq!((ids(&page), &page["next"]), (vec![5, 6, 7], &json!(7)));
    let (_, page) = get(&app, "/notes?after=117&limit=3").await;
    assert_eq!(
        (ids(&page), &page["next"]),
        (vec![118, 119, 120], &Value::Null),
        "an exactly full last page has no next"
    );

    assert_eq!(ids(&get(&app, "/notes").await.1).len(), 20, "20 is the default");
    assert_eq!(
        ids(&get(&app, "/notes?limit=100000").await.1).len(),
        100,
        "100 is the most, whatever they ask for"
    );
}

#[tokio::test]
async fn all_errors_are_json() {
    let app = app();
    let bad_body = json!({"error": "bad_body"});
    let (status, json, _) = raw(&app, "POST", "/notes", "{oops".into()).await;
    assert_eq!((status, json), (400, bad_body.clone()), "broken JSON");
    assert_eq!(
        send(&app, "POST", "/notes", json!({"text": "no title"})).await,
        (422, bad_body.clone())
    );
    assert_eq!(
        send(&app, "PATCH", "/notes/1", json!({"title": "no version"})).await,
        (422, bad_body.clone())
    );
    let huge = json!({"title": "Big", "text": "x".repeat(17 * 1024)});
    assert_eq!(send(&app, "POST", "/notes", huge).await, (413, bad_body), "more than 16 KiB");
    let fits = json!({"title": "Big", "text": "x".repeat(15 * 1024)});
    assert_eq!(send(&app, "POST", "/notes", fits).await.0, 201, "15 KiB is allowed");
    assert_eq!(
        get(&app, "/nothing").await,
        (404, json!({"error": "not_found"})),
        "an unknown path"
    );
}
