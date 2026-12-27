use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sessions_api::{COOKIE, Db, SESSION_SECONDS, app};
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery";

struct Answer {
    status: u16,
    set_cookie: String,
    body: String,
}

/// `session` is the id a browser would send.
async fn send(db: &Arc<Db>, method: &str, uri: &str, session: Option<&str>, body: Value) -> Answer {
    let mut request =
        Request::builder().method(method).uri(uri).header("content-type", "application/json");
    if let Some(id) = session {
        request = request.header("cookie", format!("theme=dark; {COOKIE}={id}; lang=en"));
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
    let response = app(db.clone()).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let set_cookie =
        response.headers().get("set-cookie").map_or("", |v| v.to_str().unwrap()).to_string();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Answer { status, set_cookie, body: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn signup(db: &Arc<Db>, email: &str, password: &str) -> u16 {
    send(db, "POST", "/signup", None, json!({"email": email, "password": password})).await.status
}

async fn try_login(db: &Arc<Db>, email: &str, password: &str) -> Answer {
    send(db, "POST", "/login", None, json!({"email": email, "password": password})).await
}

/// Logs in and returns the session id.
async fn login(db: &Arc<Db>, email: &str) -> String {
    let answer = try_login(db, email, PASSWORD).await;
    assert_eq!(answer.status, 204, "login of {email}");
    let first = answer.set_cookie.split(';').next().unwrap();
    first
        .strip_prefix(&format!("{COOKIE}="))
        .unwrap_or_else(|| panic!("no session cookie: {first:?}"))
        .to_string()
}

async fn me(db: &Arc<Db>, session: &str) -> (u16, String) {
    let answer = send(db, "GET", "/me", Some(session), Value::Null).await;
    (answer.status, answer.body)
}

async fn with_ada() -> Arc<Db> {
    let db = Arc::new(Db::default());
    assert_eq!(signup(&db, "ada@example.com", PASSWORD).await, 201);
    db
}

#[tokio::test]
async fn signup_checks_and_hashes() {
    let db = with_ada().await;
    assert_eq!(
        signup(&db, "bob@example.com", "elevenchars").await,
        422,
        "11 characters are too few"
    );
    assert_eq!(signup(&db, "ada@example.com", PASSWORD).await, 409);
    assert_eq!(
        signup(&db, "Ada@Example.com", PASSWORD).await,
        409,
        "the same address in other letters"
    );
    let users = db.users.lock().unwrap();
    assert_eq!(users.len(), 1);
    assert!(users["ada@example.com"].starts_with("$argon2id$"), "the database gets an Argon2 hash");
}

#[tokio::test]
async fn a_login_opens_a_session() {
    let db = with_ada().await;
    let id = login(&db, "ADA@example.com").await;
    let (status, body) = me(&db, &id).await;
    assert_eq!(status, 200);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), json!({"email": "ada@example.com"}));

    assert_eq!(send(&db, "GET", "/me", None, Value::Null).await.status, 401, "without a cookie");
    assert_eq!(me(&db, "made-up").await.0, 401, "with an invented id");
    assert_eq!(me(&db, "").await.0, 401, "with an empty id");
}

#[tokio::test]
async fn the_cookie_is_protected() {
    let db = with_ada().await;
    let cookie = try_login(&db, "ada@example.com", PASSWORD).await.set_cookie.to_lowercase();
    let attributes: Vec<_> = cookie.split(';').skip(1).map(str::trim).collect();
    for wanted in ["path=/", "secure", "httponly", "samesite=lax", "max-age=28800"] {
        assert!(attributes.contains(&wanted), "the cookie needs {wanted:?}, it is {cookie:?}");
    }
    assert!(!cookie.contains("domain"), "browsers refuse a __Host- cookie with a Domain");
}

#[tokio::test]
async fn ids_are_long_random_and_not_stored() {
    let db = with_ada().await;
    let (a, b) = (login(&db, "ada@example.com").await, login(&db, "ada@example.com").await);
    assert_ne!(a, b, "a new id for each login");
    assert!(
        a.len() >= 22,
        "128 bits need at least 22 characters of base64 or 32 of hex, got {a:?}"
    );
    let sessions = db.sessions.lock().unwrap();
    assert_eq!(sessions.len(), 2, "Ada may be logged in on two devices");
    for key in sessions.keys() {
        assert!(key != &a && key != &b, "whoever steals the database must not get working ids");
        assert!(
            key.len() == 64 && key.bytes().all(|c| c.is_ascii_hexdigit()),
            "SHA-256 as hex, got {key:?}"
        );
    }
}

#[tokio::test]
async fn wrong_logins_all_look_the_same() {
    let db = with_ada().await;
    let wrong_password = try_login(&db, "ada@example.com", "wrong horse battery").await;
    let wrong_email = try_login(&db, "eve@example.com", PASSWORD).await;
    assert_eq!((wrong_password.status, wrong_email.status), (401, 401));
    assert_eq!(wrong_password.body, wrong_email.body, "the text must not tell who has an account");
    assert_eq!(wrong_password.set_cookie, "");
    assert_eq!(try_login(&db, "eve@example.com", "nobody has this password").await.status, 401);
}

#[tokio::test]
async fn logout_ends_the_session_on_the_server() {
    let db = with_ada().await;
    let (phone, laptop) =
        (login(&db, "ada@example.com").await, login(&db, "ada@example.com").await);
    let answer = send(&db, "POST", "/logout", Some(&phone), Value::Null).await;
    assert_eq!(answer.status, 204);
    let cookie = answer.set_cookie.to_lowercase();
    assert!(cookie.starts_with("__host-session=;"), "an empty value, got {cookie:?}");
    assert!(
        cookie.contains("max-age=0") && cookie.contains("secure") && cookie.contains("path=/"),
        "got {cookie:?}"
    );
    assert_eq!(me(&db, &phone).await.0, 401, "a copy of the old cookie must be worthless");
    assert_eq!(me(&db, &laptop).await.0, 200, "the other device stays logged in");
}

#[tokio::test]
async fn sessions_end_after_eight_hours() {
    let db = with_ada().await;
    db.clock.store(1_000_000, Ordering::Relaxed);
    let id = login(&db, "ada@example.com").await;
    db.clock.fetch_add(SESSION_SECONDS - 1, Ordering::Relaxed);
    assert_eq!(me(&db, &id).await.0, 200, "one second before the end");
    db.clock.fetch_add(1, Ordering::Relaxed);
    assert_eq!(
        me(&db, &id).await.0,
        401,
        "Max-Age is only a wish to the browser, the server has to check"
    );
}

#[tokio::test]
async fn a_new_password_throws_out_everybody_else() {
    let db = with_ada().await;
    assert_eq!(signup(&db, "bob@example.com", PASSWORD).await, 201);
    let (here, thief) = (login(&db, "ada@example.com").await, login(&db, "ada@example.com").await);
    let bob = login(&db, "bob@example.com").await;
    let change = |old: &str, new: &str| json!({"old": old, "new": new});

    let new = "a much better password";
    assert_eq!(
        send(&db, "POST", "/password", None, change(PASSWORD, new)).await.status,
        401,
        "without a session"
    );
    assert_eq!(send(&db, "POST", "/password", Some(&here), change("wrong", new)).await.status, 401);
    assert_eq!(
        send(&db, "POST", "/password", Some(&here), change(PASSWORD, "short")).await.status,
        422
    );
    assert_eq!(me(&db, &thief).await.0, 200, "nothing has changed so far");

    assert_eq!(
        send(&db, "POST", "/password", Some(&here), change(PASSWORD, new)).await.status,
        204
    );
    assert_eq!(me(&db, &here).await.0, 200, "Ada stays logged in here");
    assert_eq!(me(&db, &thief).await.0, 401, "all her other sessions are gone");
    assert_eq!(me(&db, &bob).await.0, 200, "Bob has nothing to do with it");
    assert_eq!(
        try_login(&db, "ada@example.com", PASSWORD).await.status,
        401,
        "the old password is dead"
    );
    assert_eq!(try_login(&db, "ada@example.com", new).await.status, 204);
}
