// request_validation: Parsed is not yet valid
//
// serde checks the shape of a request: `email` is a string, `seats` is a
// number. It doesn't know that "hello" is no email address and that nobody
// books 0 seats. The crate `validator` adds such rules to a struct:
//
//     #[derive(Deserialize, Validate)]
//     struct Search {
//         #[validate(length(min = 2, max = 50, message = "needs 2 to 50 characters"))]
//         text: String,
//         #[validate(range(min = 1), custom(function = "is_even"))]
//         pages: u32,
//     }
//
// The rules do nothing until somebody calls `search.validate()`, and in one of
// forty handlers somebody will forget it. The cure is an extractor that does
// both. A handler that takes `Valid<Booking>` can't get an invalid booking.
//
// YOUR TASK:
// 1. Give `Booking` its rules, with exactly these messages:
//      email   a valid address           "is not an email address"
//      name    1 to 60 characters        "needs 1 to 60 characters"
//      seats   1 to 8                    "must be 1 to 8"
//      code    `None`, or a good voucher (see `voucher`). Write the function.
// 2. Write the extractor `Valid<T>`. Bad JSON gives the answer of axum's `Json`.
//    Broken rules give a 422 with ALL problems at once:
//      {"errors": {"email": ["is not an email address"], "seats": ["must be 1 to 8"]}}
//
// Check it:  cargo run -- check request_validation
// Stuck?     cargo run -- hint request_validation

use axum::Router;
use axum::extract::{FromRequest, Request};
use axum::response::Response;
use axum::routing::post;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use validator::{Validate, ValidationError};

#[derive(Debug, Deserialize, Validate)]
pub struct Booking {
    pub email: String,
    pub name: String,
    pub seats: u8,
    #[validate(custom(function = "voucher"))]
    pub code: Option<String>,
}

/// A voucher is "TRAIN-" and four digits. The message is "is not a voucher".
fn voucher(code: &str) -> Result<(), ValidationError> {
    todo!("check {code:?}")
}

/// Like `Json`, but the content also keeps its own rules.
pub struct Valid<T>(pub T);

impl<S, T> FromRequest<S> for Valid<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Response> {
        let _ = state;
        todo!("read and validate {}", request.uri())
    }
}

async fn book(Valid(booking): Valid<Booking>) -> String {
    format!("{} seats for {}", booking.seats, booking.name)
}

pub fn app() -> Router {
    Router::new().route("/bookings", post(book))
}
