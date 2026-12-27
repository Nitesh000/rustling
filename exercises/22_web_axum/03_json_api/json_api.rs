// json_api: What goes in, what comes out
//
// `Json<T>` works in both directions: as a parameter it reads the body into a
// `T: Deserialize`, as a result it writes a `T: Serialize`. Several parts of a
// response go into a tuple, with the status first and the body last:
//
//     (StatusCode::CREATED, [(header::LOCATION, "/pets/7".to_string())], Json(pet))
//
// It is tempting to use one struct for the request, the database and the
// response. That is how real companies published the password hashes of all
// their users: somebody adds a column, and the API sends it to the world. And
// a client that sends `"is_admin": true` gets what it asks for.
//
// YOUR TASK: `UserRow` is our database row. Give the API its own types.
// 1. `NewUser`: what a client may send. Unknown fields are an error (422).
// 2. `UserView`: what a client may see: id, displayName, email. The fields are
//    camelCase in JSON, because this API is for JavaScript programmers.
// 3. `create_user` answers 201 with a `Location: /users/<id>` header.
//
// Check it:  cargo run -- check json_api
// Stuck?     cargo run -- hint json_api

use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

/// A row of the table `users`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserRow {
    #[serde(default)]
    pub id: u64,
    pub display_name: String,
    pub email: String,
    pub password_hash: String,
    #[serde(default)]
    pub is_admin: bool,
}

/// Stands for `INSERT INTO users ... RETURNING *`.
fn insert(mut row: UserRow) -> UserRow {
    row.id = 7;
    row
}

/// Stands for a real password hash, which has an exercise of its own.
fn hash(password: &str) -> String {
    format!("$argon2id$fake${}", password.len())
}

// TODO: NewUser and UserView

async fn create_user(Json(mut row): Json<UserRow>) -> impl IntoResponse {
    row.password_hash = hash(&row.password_hash);
    Json(insert(row))
}

pub fn app() -> Router {
    Router::new().route("/users", post(create_user))
}
