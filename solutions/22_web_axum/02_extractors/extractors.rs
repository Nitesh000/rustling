// extractors: Handlers say what they need (one possible solution)

use axum::extract::{Path, Query};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router, debug_handler};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NewOrder {
    pub item: String,
    pub count: u32,
}

// `#[serde(default)]` on the struct fills every missing field from `Default`.
// `Option<Query<Paging>>` would be wrong: `?page=2` alone would still be a 400.
#[derive(Deserialize)]
#[serde(default)]
pub struct Paging {
    pub page: u32,
    pub per_page: u32,
}

impl Default for Paging {
    fn default() -> Self {
        Paging { page: 1, per_page: 20 }
    }
}

// The body is a stream that can be read only once. So the extractor that reads
// it must be the last one. All others only look at the head of the request.
#[debug_handler]
async fn add_order(
    Path(customer): Path<u64>,
    headers: HeaderMap,
    Json(order): Json<NewOrder>,
) -> (StatusCode, String) {
    let language = headers.get("accept-language").and_then(|v| v.to_str().ok()).unwrap_or("en");
    let text = format!("customer {customer}: {} x {} [{language}]", order.count, order.item);
    (StatusCode::CREATED, text)
}

#[debug_handler]
async fn list_orders(Query(paging): Query<Paging>) -> String {
    format!("page {}, {} per page", paging.page, paging.per_page)
}

pub fn app() -> Router {
    Router::new()
        .route("/orders", get(list_orders))
        .route("/customers/{customer}/orders", post(add_order))
}
