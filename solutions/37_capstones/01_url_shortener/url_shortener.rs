// url_shortener: Capstone: URL shortener (one possible solution)

pub mod code;
pub mod store;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::sync::{Arc, Mutex};
use store::{Link, Store, StoreError};

/// Seconds since 1970. Tests bring their own clock.
pub type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;

#[derive(Clone)]
pub struct App {
    pub store: Arc<Mutex<Store>>,
    pub clock: Clock,
    /// Where this service is reachable, without a slash at the end.
    pub base_url: String,
}

#[derive(Debug, Deserialize)]
pub struct NewLink {
    pub url: String,
    pub alias: Option<String>,
    pub ttl_seconds: Option<u32>,
}

/// An error on its way to the client. TODO: add what you need, for example
/// a status code and a message, and `From<StoreError>`.
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        ApiError {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }
}

impl From<StoreError> for ApiError {
    fn from(e: StoreError) -> Self {
        let (status, message) = match e {
            StoreError::NotFound => (StatusCode::NOT_FOUND, "no such link"),
            StoreError::Expired => (StatusCode::GONE, "this link has expired"),
            StoreError::AliasTaken => (StatusCode::CONFLICT, "this alias is taken"),
            StoreError::Database(e) => {
                // Details belong into our log and not into the answer.
                eprintln!("database error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            }
        };
        ApiError {
            status,
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({"error": self.message}))).into_response()
    }
}

pub fn router(app: App) -> Router {
    Router::new()
        .route("/links", post(create_link))
        .route("/links/{code}", get(stats))
        .route("/{code}", get(follow))
        .with_state(app)
}

impl App {
    /// Runs `work` on a thread where blocking is allowed.
    async fn with_store<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Store) -> T + Send + 'static,
    ) -> T {
        let store = self.store.clone();
        tokio::task::spawn_blocking(move || work(&mut store.lock().unwrap()))
            .await
            .expect("the store does not panic")
    }
}

/// Says what is wrong with an address, if anything. It must
///
/// - be at most 2048 bytes long,
/// - start with "http://" or "https://" and then have a host (a link to
///   "javascript:..." would run code in the browser of the visitor),
/// - not contain spaces or control characters,
/// - not begin with our own `base_url` (links to ourselves can form a circle).
pub fn check_url(url: &str, base_url: &str) -> Result<(), String> {
    if url.len() > 2048 {
        return Err("url: longer than 2048 bytes".into());
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("url: spaces and control characters are not allowed".into());
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    let rest = rest.ok_or("url: must start with http:// or https://")?;
    if rest.is_empty() || rest.starts_with(['/', '?', '#', ':']) {
        return Err("url: the host is missing".into());
    }
    if url.starts_with(base_url) {
        return Err("url: this is already a short link".into());
    }
    Ok(())
}

async fn create_link(
    State(app): State<App>,
    body: Result<Json<NewLink>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(new) = body.map_err(|e| ApiError::bad_request(e.body_text()))?;
    check_url(&new.url, &app.base_url).map_err(ApiError::bad_request)?;
    if let Some(alias) = &new.alias
        && !code::is_valid_alias(alias)
    {
        return Err(ApiError::bad_request(
            "alias: 3 to 32 letters, digits, - and _, not \"links\"",
        ));
    }
    let expires_at = new.ttl_seconds.map(|ttl| (app.clock)() + i64::from(ttl));
    let code = app
        .with_store(move |store| store.create(&new.url, new.alias.as_deref(), expires_at))
        .await?;
    let short_url = format!("{}/{code}", app.base_url);
    Ok((
        StatusCode::CREATED,
        Json(json!({"code": code, "short_url": short_url})),
    ))
}

/// Sends the visitor on and counts the visit.
async fn follow(
    State(app): State<App>,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let now = (app.clock)();
    let url = app.with_store(move |store| store.visit(&code, now)).await?;
    // Not 301 or 308: browsers remember those for good. We would see no more
    // visits, and an expired link would go on working.
    Ok((StatusCode::TEMPORARY_REDIRECT, [("location", url)]))
}

async fn stats(
    State(app): State<App>,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let now = (app.clock)();
    let Link { code, url, hits } = app.with_store(move |store| store.find(&code, now)).await?;
    Ok(Json(json!({"code": code, "url": url, "hits": hits})))
}
