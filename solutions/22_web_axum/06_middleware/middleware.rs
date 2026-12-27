// middleware: The guard at the wrong door (one possible solution)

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
    // A layer wraps the routes that are in the router at that moment. Routes
    // added later are outside. So "public" and "private" get a router each,
    // and the layer comes last in the private one. The next person who adds a
    // route sees at once where it belongs.
    let public = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/login", post(|| async { "token-of-ada" }));

    // `route_layer` runs only if a route matched. `layer` would also wrap the
    // 404 answer, and unknown paths would become 401.
    let private = Router::new()
        .route("/me", get(|Extension(User(name)): Extension<User>| async move { name }))
        .nest("/admin", admin())
        .route_layer(from_fn(require_user));

    public.merge(private)
}

fn admin() -> Router {
    Router::new()
        .route("/report", get(|| async { "income: 1000000" }))
        .route("/users", get(|| async { "Ada, Bob" }))
}
