// json_api: What goes in, what comes out (one possible solution)

use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

/// A row of the table `users`. It has no serde traits any more, so nobody can
/// send it to a client by accident.
#[derive(Clone, Debug)]
pub struct UserRow {
    pub id: u64,
    pub display_name: String,
    pub email: String,
    pub password_hash: String,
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

/// What a client may send.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewUser {
    display_name: String,
    email: String,
    password: String,
}

/// What a client may see. A new column stays private until somebody adds it here.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserView {
    id: u64,
    display_name: String,
    email: String,
}

impl From<UserRow> for UserView {
    fn from(row: UserRow) -> Self {
        UserView { id: row.id, display_name: row.display_name, email: row.email }
    }
}

async fn create_user(Json(new): Json<NewUser>) -> impl IntoResponse {
    let row = insert(UserRow {
        id: 0, // the database chooses it
        display_name: new.display_name,
        email: new.email,
        password_hash: hash(&new.password),
        is_admin: false, // never decided by the client
    });
    let location = [(header::LOCATION, format!("/users/{}", row.id))];
    (StatusCode::CREATED, location, Json(UserView::from(row)))
}

pub fn app() -> Router {
    Router::new().route("/users", post(create_user))
}
