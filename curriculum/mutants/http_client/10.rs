// The server doesn't understand the body of `reserve`

use std::time::Duration;

use reqwest::{StatusCode, Url};
use serde::{Deserialize, Serialize};

/// Talks to the API of the warehouse.
pub struct Warehouse {
    base: Url,
    token: String,
    http: reqwest::Client,
}

#[derive(Debug, thiserror::Error)]
pub enum WarehouseError {
    /// The warehouse has fewer pieces than we want (409).
    #[error("out of stock")]
    OutOfStock,
    /// Any other answer that is not a success.
    #[error("the warehouse answered {0}")]
    Status(u16),
    /// No answer, an answer that came too late, or one we can't read.
    #[error("no usable answer from the warehouse")]
    Http(#[from] reqwest::Error),
}

#[derive(Deserialize)]
struct Stock {
    quantity: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "UPPERCASE")]
struct NewReservation<'a> {
    sku: &'a str,
    count: u32,
}

#[derive(Deserialize)]
struct Reservation {
    id: String,
}

impl Warehouse {
    /// `base` is something like `https://warehouse.example.com`. Every request
    /// carries the token, and gives up after `timeout`.
    pub fn new(base: &str, token: &str, timeout: Duration) -> Warehouse {
        let http = reqwest::Client::builder().timeout(timeout).build().expect("a simple client");
        Warehouse { base: base.parse().expect("a valid address"), token: token.into(), http }
    }

    fn url(&self, parts: &[&str]) -> Url {
        let mut url = self.base.clone();
        // `extend` escapes special characters, so "a/b" stays one part: "a%2Fb".
        url.path_segments_mut().expect("an http address").pop_if_empty().extend(parts);
        url
    }

    /// `GET /stock/<sku>` answers `{"quantity": 5}`, or 404 for an article that
    /// the warehouse doesn't know, which is `None`.
    pub async fn stock(&self, sku: &str) -> Result<Option<u32>, WarehouseError> {
        let response = self.http.get(self.url(&["stock", sku])).bearer_auth(&self.token).send().await?;
        match response.status() {
            StatusCode::NOT_FOUND => Ok(None),
            status if status.is_success() => Ok(Some(response.json::<Stock>().await?.quantity)),
            status => Err(WarehouseError::Status(status.as_u16())),
        }
    }

    /// `POST /reservations` with `{"sku": "...", "count": 2}` answers
    /// `{"id": "..."}`. The result is that id.
    pub async fn reserve(&self, sku: &str, count: u32) -> Result<String, WarehouseError> {
        let body = NewReservation { sku, count };
        let request = self.http.post(self.url(&["reservations"])).bearer_auth(&self.token).json(&body);
        let response = request.send().await?;
        match response.status() {
            StatusCode::CONFLICT => Err(WarehouseError::OutOfStock),
            status if status.is_success() => Ok(response.json::<Reservation>().await?.id),
            status => Err(WarehouseError::Status(status.as_u16())),
        }
    }
}
