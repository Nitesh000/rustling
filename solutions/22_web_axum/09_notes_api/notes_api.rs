// notes_api: Project: a notes service (one possible solution)

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, FromRequest, Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

const MAX_TITLE: usize = 80;
const MAX_BODY: usize = 16 * 1024;
const DEFAULT_PAGE: usize = 20;
const MAX_PAGE: usize = 100;

pub fn app() -> Router {
    Router::new()
        .route("/notes", get(list).post(create))
        .route("/notes/{id}", get(show).patch(change).delete(remove))
        .fallback(|| async { ApiError::NotFound })
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(Store::default())
}

// ---- types of the API ----

#[derive(Clone, Serialize)]
struct Note {
    id: u64,
    title: String,
    text: String,
    version: u64,
}

#[derive(Deserialize)]
struct NewNote {
    title: String,
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct Change {
    version: u64,
    title: Option<String>,
    text: Option<String>,
}

#[derive(Deserialize)]
#[serde(default)]
struct Paging {
    after: u64,
    limit: usize,
}

impl Default for Paging {
    fn default() -> Self {
        Paging { after: 0, limit: DEFAULT_PAGE }
    }
}

#[derive(Serialize)]
struct Page {
    notes: Vec<Note>,
    next: Option<u64>,
}

// ---- errors ----

#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("not_found")]
    NotFound,
    #[error("conflict")]
    Conflict,
    #[error("invalid_title")]
    InvalidTitle,
    #[error("bad_body")]
    BadBody(#[from] JsonRejection),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Conflict => StatusCode::CONFLICT,
            ApiError::InvalidTitle => StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::BadBody(rejection) => rejection.status(),
        };
        (status, Json(serde_json::json!({ "error": self.to_string() }))).into_response()
    }
}

/// Like `Json`, but its rejection is our own error. Handlers can use it like
/// `Json`, and nobody can forget to convert the rejection.
#[derive(FromRequest)]
#[from_request(via(Json), rejection(ApiError))]
struct Body<T>(T);

// ---- storage ----

/// The map and the last id are behind one lock, so they always fit together.
#[derive(Default)]
struct Notes {
    last_id: u64,
    by_id: BTreeMap<u64, Note>, // sorted, which makes paging simple
}

#[derive(Clone, Default)]
struct Store(Arc<Mutex<Notes>>);

impl Store {
    fn lock(&self) -> MutexGuard<'_, Notes> {
        self.0.lock().unwrap()
    }
}

// ---- handlers ----

fn valid_title(raw: &str) -> Result<String, ApiError> {
    let title = raw.trim();
    match title.chars().count() {
        1..=MAX_TITLE => Ok(title.to_string()),
        _ => Err(ApiError::InvalidTitle),
    }
}

async fn create(
    State(store): State<Store>,
    Body(new): Body<NewNote>,
) -> Result<impl IntoResponse, ApiError> {
    let title = valid_title(&new.title)?;
    let mut notes = store.lock();
    notes.last_id += 1;
    let note = Note { id: notes.last_id, title, text: new.text, version: 1 };
    notes.by_id.insert(note.id, note.clone());
    let location = [(header::LOCATION, format!("/notes/{}", note.id))];
    Ok((StatusCode::CREATED, location, Json(note)))
}

async fn list(State(store): State<Store>, Query(paging): Query<Paging>) -> Json<Page> {
    let limit = paging.limit.clamp(1, MAX_PAGE);
    let notes = store.lock();
    // Ask for one more than the page holds: if it is there, there is a next page.
    let start = paging.after.saturating_add(1);
    let mut page: Vec<Note> =
        notes.by_id.range(start..).take(limit + 1).map(|(_, note)| note.clone()).collect();
    let more = page.len() > limit;
    page.truncate(limit);
    let next = page.last().filter(|_| more).map(|note| note.id);
    Json(Page { notes: page, next })
}

async fn show(State(store): State<Store>, Path(id): Path<u64>) -> Result<Json<Note>, ApiError> {
    store.lock().by_id.get(&id).cloned().map(Json).ok_or(ApiError::NotFound)
}

async fn change(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Body(change): Body<Change>,
) -> Result<Json<Note>, ApiError> {
    // Check everything before changing anything.
    let title = change.title.as_deref().map(valid_title).transpose()?;
    // One lock for "compare the version" and "save", or two savers could both
    // pass the check. In SQL: UPDATE ... WHERE id = ? AND version = ?
    let mut notes = store.lock();
    let note = notes.by_id.get_mut(&id).ok_or(ApiError::NotFound)?;
    if note.version != change.version {
        return Err(ApiError::Conflict);
    }
    if let Some(title) = title {
        note.title = title;
    }
    if let Some(text) = change.text {
        note.text = text;
    }
    note.version += 1;
    Ok(Json(note.clone()))
}

async fn remove(State(store): State<Store>, Path(id): Path<u64>) -> Result<StatusCode, ApiError> {
    store.lock().by_id.remove(&id).map(|_| StatusCode::NO_CONTENT).ok_or(ApiError::NotFound)
}
