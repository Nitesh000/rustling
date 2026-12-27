// routes: A menu for requests (one possible solution)

use axum::Router;
use axum::extract::Path;
use axum::http::{StatusCode, Uri};
use axum::routing::get;

pub fn app() -> Router {
    // The version prefix is written once. A v2 can live next to it later.
    let v1 = Router::new()
        .route("/books", get(list_books).post(add_book))
        .route("/books/{id}", get(show_book));

    Router::new()
        .route("/health", get(health))
        .nest("/api/v1", v1)
        .route("/files/{*path}", get(show_file))
        .fallback(not_found)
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
