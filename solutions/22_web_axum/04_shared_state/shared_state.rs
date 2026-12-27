// shared_state: The show that never sells out (one possible solution)

use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;

// Every request gets a clone of `Shop`. Cloning a plain `Seats` copied the
// numbers, so each request sold its own private seats and threw them away.
// Cloning an `Arc` copies a pointer: all clones see the same `Seats`.
#[derive(Clone)]
struct Shop {
    show: Arc<str>, // never changes, so it needs no lock
    seats: Arc<Mutex<Seats>>,
}

#[derive(Clone, Serialize)]
struct Seats {
    free: u32,
    sold_to: Vec<String>,
}

async fn title(State(shop): State<Shop>) -> String {
    shop.show.to_string()
}

async fn seats(State(shop): State<Shop>) -> Json<Seats> {
    Json(shop.seats.lock().unwrap().clone())
}

async fn book(State(shop): State<Shop>, Path(name): Path<String>) -> (StatusCode, String) {
    // One lock for the check and the booking. Unlocking in between would let
    // two requests both see the last free seat.
    // std's Mutex is right here: nothing is awaited while it is locked.
    let mut seats = shop.seats.lock().unwrap();
    if seats.free == 0 {
        return (StatusCode::CONFLICT, "sold out".into());
    }
    seats.free -= 1;
    seats.sold_to.push(name.clone());
    (StatusCode::CREATED, format!("one ticket for {name}"))
}

pub fn app(show: &str, free: u32) -> Router {
    let stock = Seats { free, sold_to: vec![] };
    let shop = Shop { show: show.into(), seats: Arc::new(Mutex::new(stock)) };
    Router::new()
        .route("/", get(title))
        .route("/seats", get(seats))
        .route("/book/{name}", post(book))
        .with_state(shop)
}
