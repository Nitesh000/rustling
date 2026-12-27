// api_errors: Errors a client can use
//
// A handler may return `Result<T, E>` if both sides implement `IntoResponse`.
// With one error type for the whole API, handlers can use `?` everywhere, and
// every error looks the same to the client:
//
//     {"error": {"code": "account_not_found", "message": "no account 9"}}
//
// Programs read `code`, which never changes. People read `message`.
//
// Internal errors are different: "connection to 10.0.3.7 refused, user=bank"
// helps an attacker and nobody else. Log the details, and answer with a 500
// that says nothing.
//
// YOUR TASK: implement `IntoResponse` for `ApiError`.
//
//     variant           status  code                message
//     NotFound          404     account_not_found   its Display text
//     TooLittleMoney    409     too_little_money    its Display text
//     BadBody           whatever `rejection.status()` says,
//                               bad_body            `rejection.body_text()`
//     Database          500     internal            "something went wrong on our side"
//
// and log the details of `Database` with `tracing::error!`. Then make the
// handler `transfer` use `?` for the body too: at the moment its answer for
// broken JSON is plain text and not our format.
//
// Check it:  cargo run -- check api_errors
// Stuck?     cargo run -- hint api_errors

use axum::extract::rejection::JsonRejection;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;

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
        todo!("turn {self:?} into a response")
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

async fn transfer(Json(t): Json<Transfer>) -> Result<String, ApiError> {
    let balance = balance(t.from)?.ok_or(ApiError::NotFound(t.from))?;
    if balance < t.amount {
        return Err(ApiError::TooLittleMoney { account: t.from, balance });
    }
    Ok(format!("sent {}", t.amount))
}

pub fn app() -> Router {
    Router::new().route("/transfers", post(transfer))
}
