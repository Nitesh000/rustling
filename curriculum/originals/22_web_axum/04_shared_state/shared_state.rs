// shared_state: The show that never sells out
//
// Handlers are plain functions, so what they share (a database pool, counters,
// settings) comes in as an extractor:
//
//     async fn show(State(app): State<AppState>) -> String { ... }
//
//     Router::new().route("/", get(show)).with_state(app)
//
// axum gives every request a clone of the state. That is why the state must
// implement `Clone`.
//
// YOUR TASK: this ticket shop is live, and it went wrong. The office reports
// that `GET /seats` always shows the same number, and that far more tickets
// were sold than there are seats. Nothing crashes, and the compiler has no
// complaints. Find out why and repair it. The tests also send many bookings
// at the same moment.
//
// Check it:  cargo run -- check shared_state
// Stuck?     cargo run -- hint shared_state

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;

#[derive(Clone)]
struct Shop {
    show: String,
    seats: Seats,
}

#[derive(Clone, Serialize)]
struct Seats {
    free: u32,
    sold_to: Vec<String>,
}

async fn title(State(shop): State<Shop>) -> String {
    shop.show
}

async fn seats(State(shop): State<Shop>) -> Json<Seats> {
    Json(shop.seats)
}

async fn book(State(mut shop): State<Shop>, Path(name): Path<String>) -> (StatusCode, String) {
    if shop.seats.free == 0 {
        return (StatusCode::CONFLICT, "sold out".into());
    }
    shop.seats.free -= 1;
    shop.seats.sold_to.push(name.clone());
    (StatusCode::CREATED, format!("one ticket for {name}"))
}

pub fn app(show: &str, free: u32) -> Router {
    let shop = Shop { show: show.into(), seats: Seats { free, sold_to: vec![] } };
    Router::new()
        .route("/", get(title))
        .route("/seats", get(seats))
        .route("/book/{name}", post(book))
        .with_state(shop)
}
