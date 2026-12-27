// sessions_api: Project: sign up, log in, log out (one possible solution)

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const COOKIE: &str = "__Host-session";
pub const SESSION_SECONDS: u64 = 8 * 60 * 60;
const MIN_PASSWORD: usize = 12;

/// Stands for the database.
#[derive(Default)]
pub struct Db {
    /// email in lower case -> password hash
    pub users: Mutex<HashMap<String, String>>,
    /// SHA-256 of the session id, as hex in lower case -> session
    pub sessions: Mutex<HashMap<String, Session>>,
    /// Seconds. The tests turn this clock.
    pub clock: AtomicU64,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub email: String,
    pub expires: u64,
}

impl Db {
    pub fn now(&self) -> u64 {
        self.clock.load(Ordering::Relaxed)
    }
}

/// Real services use `Argon2::default()`.
pub fn argon2() -> Argon2<'static> {
    Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(64, 1, 1, None).expect("valid costs"),
    )
}

pub fn app(db: Arc<Db>) -> Router {
    Router::new()
        .route("/signup", post(signup))
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/logout", post(logout))
        .route("/password", post(change_password))
        .with_state(db)
}

// ---- passwords ----

/// Compared with when there is no such user, so that both cases take as long.
static DUMMY: LazyLock<String> = LazyLock::new(|| hash_now("nobody has this password"));

fn hash_now(password: &str) -> String {
    argon2().hash_password(password.as_bytes()).expect("hashing works").to_string()
}

async fn hash(password: String) -> String {
    // Argon2 keeps a core busy. On an async thread it would block everybody.
    tokio::task::spawn_blocking(move || hash_now(&password)).await.expect("hashing doesn't panic")
}

/// `stored` is None if there is no such user. Then the answer is always false.
async fn password_fits(password: String, stored: Option<String>) -> bool {
    let check = move || {
        let known = stored.is_some();
        let stored = stored.unwrap_or_else(|| DUMMY.clone());
        let Ok(hash) = PasswordHash::new(&stored) else { return false };
        argon2().verify_password(password.as_bytes(), &hash).is_ok() && known
    };
    tokio::task::spawn_blocking(check).await.expect("checking doesn't panic")
}

fn long_enough(password: &str) -> Result<(), StatusCode> {
    if password.chars().count() < MIN_PASSWORD {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    } else {
        Ok(())
    }
}

// ---- sessions ----

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Under this key a session is stored. A stolen database has no usable ids.
fn key_of(id: &str) -> String {
    hex(&Sha256::digest(id))
}

fn cookie(value: &str, max_age: u64) -> [(header::HeaderName, String); 1] {
    // Deleting works only if the attributes are the same as when it was set.
    let text =
        format!("{COOKIE}={value}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age={max_age}");
    [(header::SET_COOKIE, text)]
}

/// The session of a request. A handler with this parameter needs a login.
struct Current {
    key: String,
    email: String,
}

impl FromRequestParts<Arc<Db>> for Current {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, db: &Arc<Db>) -> Result<Self, StatusCode> {
        let id = parts
            .headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|line| line.to_str().ok())
            .flat_map(|line| line.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find_map(|(name, value)| (name == COOKIE).then_some(value))
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let key = key_of(id);
        let mut sessions = db.sessions.lock().unwrap();
        let session = sessions.get(&key).cloned().ok_or(StatusCode::UNAUTHORIZED)?;
        // The browser forgets the cookie by itself, but a thief doesn't.
        if session.expires <= db.now() {
            sessions.remove(&key);
            return Err(StatusCode::UNAUTHORIZED);
        }
        Ok(Current { key, email: session.email })
    }
}

// ---- handlers ----

#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

async fn signup(
    State(db): State<Arc<Db>>,
    Json(new): Json<Credentials>,
) -> Result<StatusCode, StatusCode> {
    long_enough(&new.password)?;
    let hash = hash(new.password).await;
    // Look and insert under one lock: two signups at once can't both win.
    let mut users = db.users.lock().unwrap();
    let email = new.email.to_lowercase();
    if users.contains_key(&email) {
        return Err(StatusCode::CONFLICT);
    }
    users.insert(email, hash);
    Ok(StatusCode::CREATED)
}

async fn login(
    State(db): State<Arc<Db>>,
    Json(who): Json<Credentials>,
) -> Result<impl IntoResponse, StatusCode> {
    let email = who.email.to_lowercase();
    let stored = db.users.lock().unwrap().get(&email).cloned(); // unlocked again after this line
    if !password_fits(who.password, stored).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    // Always a new id. Keeping one from before the login would let an attacker
    // plant an id that they know ("session fixation").
    let id = hex(&rand::random::<[u8; 32]>());
    let session = Session { email, expires: db.now() + SESSION_SECONDS };
    db.sessions.lock().unwrap().insert(key_of(&id), session);
    Ok((StatusCode::NO_CONTENT, cookie(&id, SESSION_SECONDS)))
}

async fn me(current: Current) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "email": current.email }))
}

/// Without a session there is nothing to delete, but the cookie goes anyway.
async fn logout(
    State(db): State<Arc<Db>>,
    current: Result<Current, StatusCode>,
) -> impl IntoResponse {
    if let Ok(current) = current {
        db.sessions.lock().unwrap().remove(&current.key);
    }
    (StatusCode::NO_CONTENT, cookie("", 0))
}

#[derive(Deserialize)]
struct NewPassword {
    old: String,
    new: String,
}

async fn change_password(
    State(db): State<Arc<Db>>,
    current: Current,
    Json(change): Json<NewPassword>,
) -> Result<StatusCode, StatusCode> {
    let stored = db.users.lock().unwrap().get(&current.email).cloned();
    if !password_fits(change.old, stored).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    long_enough(&change.new)?;
    let hash = hash(change.new).await;
    db.users.lock().unwrap().insert(current.email.clone(), hash);
    // People change their password because somebody else may know it.
    db.sessions.lock().unwrap().retain(|key, s| s.email != current.email || *key == current.key);
    Ok(StatusCode::NO_CONTENT)
}
