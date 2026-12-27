// middleware: The guard at the wrong door
//
// Middleware is code that runs around handlers: logging, limits, a check who
// is calling. `from_fn` turns an async function into middleware:
//
//     async fn log(request: Request, next: Next) -> Response {
//         println!("{} {}", request.method(), request.uri());
//         next.run(request).await // calls the handler (or the next middleware)
//     }
//
//     Router::new().route("/", get(home)).layer(from_fn(log))
//
// Middleware can stop a request by returning early. It can also leave a value
// in `request.extensions_mut()`, where handlers get it with `Extension(user)`.
//
// YOUR TASK: a security test of this app found three problems:
//   - the report at /admin/report can be read without a token
//   - /health needs a token, so the load balancer thinks the app is dead
//   - a typo in the address gives 401 instead of 404, which confuses everybody
// Only /me and /admin/* are for users with a token. The guard function itself
// is fine. Repair the way it is put to use.
//
// Check it:  cargo run -- check middleware
// Stuck?     cargo run -- hint middleware

use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Extension, Router};

#[derive(Clone)]
struct User(&'static str);

/// Stands for a real check of the token.
fn user_for(token: &str) -> Option<User> {
    match token {
        "Bearer token-of-ada" => Some(User("Ada")),
        "Bearer token-of-bob" => Some(User("Bob")),
        _ => None,
    }
}

async fn require_user(mut request: Request, next: Next) -> Result<Response, StatusCode> {
    let token = request.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
    let user = token.and_then(user_for).ok_or(StatusCode::UNAUTHORIZED)?;
    request.extensions_mut().insert(user);
    Ok(next.run(request).await)
}

pub fn app() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/login", post(|| async { "token-of-ada" }))
        .route("/me", get(|Extension(User(name)): Extension<User>| async move { name }))
        .layer(from_fn(require_user))
        .nest("/admin", admin())
}

fn admin() -> Router {
    Router::new()
        .route("/report", get(|| async { "income: 1000000" }))
        .route("/users", get(|| async { "Ada, Bob" }))
}
