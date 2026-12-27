// api_errors: Errors a client can use (one possible solution)

use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, thiserror::Error)]
#[error("connection to {host} lost")]
pub struct DbError {
    pub host: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("no account {0}")]
    NotFound(u32),
    #[error("account {account} has only {balance}")]
    TooLittleMoney { account: u32, balance: u32 },
    #[error("bad body")]
    BadBody(#[from] JsonRejection),
    #[error("database error")]
    Database(#[from] DbError),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        // No `_ =>` arm: whoever adds a variant has to decide what clients see.
        let (status, code, message) = match &self {
            ApiError::NotFound(_) => (StatusCode::NOT_FOUND, "account_not_found", self.to_string()),
            ApiError::TooLittleMoney { .. } => {
                (StatusCode::CONFLICT, "too_little_money", self.to_string())
            }
            ApiError::BadBody(rejection) => (rejection.status(), "bad_body", rejection.body_text()),
            ApiError::Database(source) => {
                // The one place where every internal error passes: log it here.
                tracing::error!(error = %source, "database error");
                let message = "something went wrong on our side".to_string();
                (StatusCode::INTERNAL_SERVER_ERROR, "internal", message)
            }
        };
        (status, Json(json!({ "error": { "code": code, "message": message } }))).into_response()
    }
}

/// Account 1 has 100, account 2 has 5, and the shard with account 13 is down.
fn balance(account: u32) -> Result<Option<u32>, DbError> {
    match account {
        1 => Ok(Some(100)),
        2 => Ok(Some(5)),
        13 => Err(DbError { host: "10.0.3.7".into() }),
        _ => Ok(None),
    }
}

#[derive(Deserialize)]
struct Transfer {
    from: u32,
    amount: u32,
}

// `Result<Json<T>, JsonRejection>` as a parameter: axum calls the handler even
// if the body is bad, and hands over the reason. `?` turns it into our error.
async fn transfer(body: Result<Json<Transfer>, JsonRejection>) -> Result<String, ApiError> {
    let Json(t) = body?;
    let balance = balance(t.from)?.ok_or(ApiError::NotFound(t.from))?;
    if balance < t.amount {
        return Err(ApiError::TooLittleMoney { account: t.from, balance });
    }
    Ok(format!("sent {}", t.amount))
}

pub fn app() -> Router {
    Router::new().route("/transfers", post(transfer))
}
