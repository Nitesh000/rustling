use axum::body::{Body, to_bytes};
use axum::http::Request;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;
use url_shortener::code::{CODES, code_for, is_valid_alias};
use url_shortener::store::{Store, StoreError};
use url_shortener::{App, check_url, router};

const URL: &str = "https://example.com/a?b=c#d";

#[test]
fn code_has_six_digits_in_base_62() {
    assert_eq!(code_for(0), "000000");
    assert_eq!(code_for(1), "bjPLZD");
    assert_eq!(code_for(2), "DSoh8Q");
    assert_eq!(code_for(CODES - 1), "OGaeQn", "big ids must not overflow");
}

#[test]
fn code_is_different_for_every_id() {
    let codes: HashSet<_> = (0..20_000).map(code_for).collect();
    assert_eq!(codes.len(), 20_000);
    assert!(codes.iter().all(|c| c.len() == 6));
}

#[test]
fn code_aliases() {
    for good in ["abc", "Summer-Sale_2030", &"x".repeat(32)] {
        assert!(is_valid_alias(good), "{good}");
    }
    for bad in [
        "",
        "ab",
        &"x".repeat(33),
        "a/b",
        "a b",
        "tür",
        "a.b",
        "links",
    ] {
        assert!(!is_valid_alias(bad), "{bad:?} must be refused");
    }
}

fn store() -> Store {
    Store::open(Path::new(":memory:")).unwrap()
}

#[test]
fn store_creates_finds_and_counts() {
    let mut s = store();
    let code = s.create(URL, None, None).unwrap();
    assert_eq!(code, code_for(1), "the first link has the id 1");
    assert_eq!(s.visit(&code, 0).as_deref(), Ok(URL));
    assert_eq!(s.visit(&code, 0).as_deref(), Ok(URL));
    let link = s.find(&code, 0).unwrap();
    assert_eq!((link.code, link.url.as_str(), link.hits), (code, URL, 2));
    assert_eq!(s.find("nothing", 0), Err(StoreError::NotFound));
    assert_ne!(
        s.create(URL, None, None).unwrap(),
        code_for(1),
        "two links to one address are two links"
    );
}

#[test]
fn store_aliases_are_unique() {
    let mut s = store();
    assert_eq!(s.create(URL, Some("sale"), None).as_deref(), Ok("sale"));
    assert_eq!(
        s.create("https://other.example", Some("sale"), None),
        Err(StoreError::AliasTaken)
    );
    assert_eq!(
        s.find("sale", 0).unwrap().url,
        URL,
        "the first owner keeps the alias"
    );
}

#[test]
fn store_survives_an_alias_that_looks_like_a_code() {
    let mut s = store();
    for id in 2..6 {
        s.create("https://alias.example", Some(&code_for(id)), None)
            .unwrap();
    }
    for _ in 0..5 {
        let code = s
            .create(URL, None, None)
            .expect("a collision is our problem, and not one of the visitor");
        assert_eq!(s.find(&code, 0).unwrap().url, URL);
    }
}

#[test]
fn store_links_expire() {
    let mut s = store();
    let code = s.create(URL, None, Some(100)).unwrap();
    assert!(s.visit(&code, 99).is_ok());
    assert_eq!(s.visit(&code, 100), Err(StoreError::Expired));
    assert_eq!(s.find(&code, 1000), Err(StoreError::Expired));
}

#[test]
fn store_keeps_links_after_a_restart() {
    let path = std::env::temp_dir().join(format!("url_shortener_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let code = Store::open(&path).unwrap().create(URL, None, None).unwrap();
    let found = Store::open(&path).unwrap().find(&code, 0);
    let _ = std::fs::remove_file(&path);
    assert_eq!(found.unwrap().url, URL);
}

#[test]
fn check_url_accepts_only_web_addresses() {
    let check = |url: &str| check_url(url, "https://sho.rt");
    for good in [
        URL,
        "http://localhost:3000",
        "https://example.com/?q=%20",
        "https://münchen.example/",
    ] {
        assert_eq!(check(good), Ok(()), "{good}");
    }
    let long = format!("https://example.com/{}", "x".repeat(2048));
    for bad in [
        "",
        "example.com",
        "javascript:alert(1)",
        "ftp://a.b",
        "https://",
        "https:///path",
        "https://a.b/c d",
        "https://a.b/\r\nSet-Cookie: x=1",
        "https://sho.rt/abc",
        &long,
    ] {
        assert!(check(bad).is_err(), "{bad:?} must be refused");
    }
}

struct Client {
    app: App,
    now: Arc<AtomicI64>,
}

impl Client {
    fn new() -> Self {
        let now = Arc::new(AtomicI64::new(1000));
        let n = now.clone();
        let clock = Arc::new(move || n.load(Ordering::SeqCst));
        let app = App {
            store: Arc::new(Mutex::new(store())),
            clock,
            base_url: "https://sho.rt".into(),
        };
        Client { app, now }
    }

    /// Returns status, Location and JSON body.
    async fn send(&self, method: &str, path: &str, body: &str) -> (u16, Option<String>, Value) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json");
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = router(self.app.clone()).oneshot(request).await.unwrap();
        let location = response
            .headers()
            .get("location")
            .map(|l| l.to_str().unwrap().to_string());
        let status = response.status().as_u16();
        let bytes = to_bytes(response.into_body(), 100_000).await.unwrap();
        (
            status,
            location,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn post(&self, body: Value) -> (u16, Value) {
        let (status, _, json) = self.send("POST", "/links", &body.to_string()).await;
        (status, json)
    }
}

#[tokio::test]
async fn http_create_follow_and_count() {
    let c = Client::new();
    let (status, body) = c.post(json!({"url": URL})).await;
    assert_eq!(status, 201, "{body}");
    let code = body["code"].as_str().unwrap().to_string();
    assert_eq!(body["short_url"], format!("https://sho.rt/{code}"));
    for _ in 0..3 {
        let (status, location, _) = c.send("GET", &format!("/{code}"), "").await;
        assert_eq!((status, location.as_deref()), (307, Some(URL)));
    }
    let (status, _, body) = c.send("GET", &format!("/links/{code}"), "").await;
    assert_eq!(
        (status, body),
        (200, json!({"code": code, "url": URL, "hits": 3})),
        "looking at the statistics is not a hit"
    );
}

#[tokio::test]
async fn http_errors_are_json_with_the_right_status() {
    let c = Client::new();
    assert_eq!(c.post(json!({"url": URL, "alias": "sale"})).await.0, 201);
    let cases = [
        (400, json!({"url": "javascript:alert(1)"})),
        (400, json!({"url": URL, "alias": "a b"})),
        (400, json!({"url": URL, "alias": "links"})),
        (400, json!({"link": URL})),
        (400, json!({"url": URL, "ttl_seconds": -5})),
        (409, json!({"url": URL, "alias": "sale"})),
    ];
    for (want, body) in cases {
        let (status, answer) = c.post(body.clone()).await;
        assert_eq!(status, want, "for {body}, answer: {answer}");
        assert!(
            answer["error"].is_string(),
            "no {{\"error\": ...}} for {body}: {answer}"
        );
    }
    let (status, _, answer) = c.send("POST", "/links", "{broken").await;
    assert!(
        status == 400 && answer["error"].is_string(),
        "broken JSON: {status} {answer}"
    );
    for path in ["/nothing", "/links/nothing"] {
        let (status, _, answer) = c.send("GET", path, "").await;
        assert!(
            status == 404 && answer["error"].is_string(),
            "{path}: {status} {answer}"
        );
    }
}

#[tokio::test]
async fn http_expired_links_are_gone() {
    let c = Client::new();
    c.post(json!({"url": URL, "alias": "flash", "ttl_seconds": 60}))
        .await;
    c.now.store(1059, Ordering::SeqCst);
    assert_eq!(c.send("GET", "/flash", "").await.0, 307);
    c.now.store(1060, Ordering::SeqCst);
    assert_eq!(c.send("GET", "/flash", "").await.0, 410);
    assert_eq!(c.send("GET", "/links/flash", "").await.0, 410);
}
