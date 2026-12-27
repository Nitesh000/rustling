// url_shortener: Capstone: URL shortener
//
// A complete small web service: people send a long address and get a short one.
//
//     POST /links       {"url": "https://...", "alias": "sale", "ttl_seconds": 60}
//                       alias and ttl_seconds are optional
//                       201 {"code": "sale", "short_url": "https://sho.rt/sale"}
//     GET  /{code}      307 with the header Location: https://...
//     GET  /links/{code}   200 {"code": ..., "url": ..., "hits": 3}
//
// Every error is JSON, {"error": "what is wrong"}, with one of these codes:
//
//     400  the body, the address or the alias is not valid
//     404  no such link
//     409  the alias is taken
//     410  the link has expired (both GET routes)
//
// The program has three layers, and each knows only the one below:
//
//     url_shortener.rs   HTTP: JSON, status codes, validation of the input
//     store.rs           the database
//     code.rs            turns numbers into short codes
//
// YOUR TASK: fill in every `todo!()`. Suggested order:
//
// 1. code.rs. No other file is needed for it.
// 2. store.rs: `open`, `create`, `find`, then the counting in `visit`.
// 3. `check_url` below, then `create_link`, `follow` and `stats`.
//
// Database calls block the thread, and an async server has only a few threads.
// So handlers reach the store through `with_store`, which is given.
//
// Check it:  cargo run -- check url_shortener
// Stuck?     cargo run -- hint url_shortener

pub mod code;
pub mod store;

use axum::extract::{Path, State};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use store::Store;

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
pub struct ApiError {}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        todo!("answer with {self:?}")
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
    todo!("check {url:?}, we are {base_url}")
}

async fn create_link(
    State(app): State<App>,
    Json(new): Json<NewLink>,
) -> Result<Response, ApiError> {
    // TODO: broken JSON must give our kind of error as well, so change the type
    // of the second parameter.
    let _ = app.with_store(|_store| ()).await; // this is how you call the store
    todo!("create {new:?} at {} for {}", (app.clock)(), app.base_url)
}

/// Sends the visitor on and counts the visit.
async fn follow(State(app): State<App>, Path(code): Path<String>) -> Result<Response, ApiError> {
    todo!("follow {code} at {}", (app.clock)())
}

async fn stats(State(app): State<App>, Path(code): Path<String>) -> Result<Response, ApiError> {
    todo!("statistics of {code} at {}", (app.clock)())
}
