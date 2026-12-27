// request_validation: Parsed is not yet valid (one possible solution)

use std::collections::BTreeMap;

use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use validator::{Validate, ValidationError, ValidationErrors};

#[derive(Debug, Deserialize, Validate)]
pub struct Booking {
    #[validate(email(message = "is not an email address"))]
    pub email: String,
    #[validate(length(min = 1, max = 60, message = "needs 1 to 60 characters"))]
    pub name: String,
    #[validate(range(min = 1, max = 8, message = "must be 1 to 8"))]
    pub seats: u8,
    #[validate(custom(function = "voucher"))]
    pub code: Option<String>,
}

/// A voucher is "TRAIN-" and four digits. The message is "is not a voucher".
fn voucher(code: &str) -> Result<(), ValidationError> {
    // `parse::<u16>()` would also accept "+123", so look at the digits.
    let good = code
        .strip_prefix("TRAIN-")
        .is_some_and(|n| n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()));
    if good {
        Ok(())
    } else {
        Err(ValidationError::new("voucher").with_message("is not a voucher".into()))
    }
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
        // Let `Json` do its part, with its limits and its error answers.
        let Json(value) =
            Json::<T>::from_request(request, state).await.map_err(IntoResponse::into_response)?;
        value.validate().map_err(|errors| refuse(&errors))?;
        Ok(Valid(value))
    }
}

/// `ValidationErrors` can be serialized directly, but then the answer contains
/// the rejected values too, for example a password. So pick what we show.
fn refuse(errors: &ValidationErrors) -> Response {
    let mut fields: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (field, problems) in errors.field_errors() {
        let texts = problems.iter().map(|p| p.message.as_deref().unwrap_or(&p.code).to_string());
        fields.insert(field.to_string(), texts.collect());
    }
    (StatusCode::UNPROCESSABLE_ENTITY, Json(serde_json::json!({ "errors": fields })))
        .into_response()
}

async fn book(Valid(booking): Valid<Booking>) -> String {
    format!("{} seats for {}", booking.seats, booking.name)
}

pub fn app() -> Router {
    Router::new().route("/bookings", post(book))
}
