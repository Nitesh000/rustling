// extractors: Handlers say what they need
//
// A handler's parameters are extractors. axum fills them from the request, and
// if that is impossible it answers with a 4xx error and never calls you:
//
//     Path(id): Path<u64>            the variable part of the path
//     Query(page): Query<Page>       what follows the `?`
//     headers: HeaderMap             all headers
//     Json(order): Json<NewOrder>    the body, as JSON
//
// The compiler's message for a bad handler is famous for being confusing:
// "the trait bound `fn(...) -> ...: Handler<_, _>` is not satisfied". The
// attribute `#[debug_handler]` above a handler makes it point at the culprit.
//
// YOUR TASK:
// 1. Make it compile. Read what `#[debug_handler]` reports.
// 2. Then the tests complain about `GET /orders`: both parts of the query are
//    optional. The page starts at 1, and `per_page` is 20 unless given.
//
// Check it:  cargo run -- check extractors
// Stuck?     cargo run -- hint extractors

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

#[derive(Deserialize)]
pub struct Paging {
    pub page: u32,
    pub per_page: u32,
}

#[debug_handler]
async fn add_order(
    Json(order): Json<NewOrder>,
    Path(customer): Path<u64>,
    headers: HeaderMap,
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
