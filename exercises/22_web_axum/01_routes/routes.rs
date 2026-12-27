// routes: A menu for requests
//
// An axum app is a `Router`: a table that says which function answers which
// request. Such a function is called a handler.
//
//     Router::new()
//         .route("/pets", get(list_pets).post(add_pet)) // two methods, one path
//         .route("/pets/{name}", get(show_pet))         // {name} matches one part
//         .fallback(not_found)                          // nothing else matched
//
// A handler takes the variable part of the path with `Path(name)`. A whole
// router can hang below a prefix: `.nest("/v1", other_router)`.
//
// Many tutorials on the web write `/pets/:name`. That was axum 0.7. Since 0.8
// it is `/pets/{name}`, and the old form panics when the router is built.
//
// YOUR TASK: the handlers are ready. Write `app`, so that these work:
//
//     GET  /health             health
//     GET  /api/v1/books       list_books
//     POST /api/v1/books       add_book
//     GET  /api/v1/books/{id}  show_book
//     GET  /files/{*path}      show_file  (`{*path}` matches many parts: a/b/c)
//     anything else            not_found
//
// Check it:  cargo run -- check routes
// Stuck?     cargo run -- hint routes

use axum::Router;
use axum::extract::Path;
use axum::http::{StatusCode, Uri};
use axum::routing::get;

pub fn app() -> Router {
    // TODO: the other routes
    Router::new().route("/health", get(health))
}

pub async fn health() -> &'static str {
    "ok"
}

pub async fn list_books() -> &'static str {
    "Dune, Emma"
}

pub async fn add_book(title: String) -> (StatusCode, String) {
    (StatusCode::CREATED, format!("added {title}"))
}

/// `Path<u32>` also checks: `/books/abc` is answered with 400 Bad Request.
pub async fn show_book(Path(id): Path<u32>) -> String {
    format!("book {id}")
}

pub async fn show_file(Path(path): Path<String>) -> String {
    format!("file {path}")
}

pub async fn not_found(uri: Uri) -> (StatusCode, String) {
    (StatusCode::NOT_FOUND, format!("nothing at {}", uri.path()))
}
