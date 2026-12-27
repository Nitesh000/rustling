// sessions_api: Project: sign up, log in, log out
//
// Most websites don't need tokens like JWT. A session is simpler and can be
// ended at any time: after the login, the server makes up a long random id,
// remembers whose it is, and gives it to the browser in a cookie:
//
//     set-cookie: __Host-session=<id>; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=28800
//
// The browser sends it back with every request: `cookie: theme=dark; __Host-session=<id>`.
// HttpOnly hides it from JavaScript. Secure means HTTPS only. SameSite=Lax
// keeps it out of forms on other websites. The prefix `__Host-` makes the
// browser insist on Secure and Path=/.
//
// Whoever has the id is logged in. So treat it like a password: at least 128
// random bits, and the database gets only its SHA-256. (Fast hashes are fine
// here: nobody can guess a random id. Passwords need Argon2.)
//
// YOUR TASK: write `app`. Bodies are JSON {"email", "password"}. Answers other
// than GET /me have no body, or any body you like.
//
//   POST /signup    201. 422 if the password has fewer than 12 characters.
//                   409 if the email is taken. Ada@Example.com and
//                   ada@example.com are the same: store it in lower case.
//   POST /login     204 and the cookie above. A new id each time. 401 if the
//                   email or the password is wrong, with exactly the same
//                   answer in both cases.
//   GET  /me        200 {"email": "..."}, or 401 without a valid session.
//   POST /logout    204. Deletes the session on the server, and the cookie with
//                   the same attributes, no value and `Max-Age=0`.
//   POST /password  needs a session. Body {"old", "new"}. 401 if `old` is wrong,
//                   422 if `new` is too short, else 204. Deletes all sessions
//                   of this user except the current one.
//
// A session ends 8 hours after the login. Ask `db.now()` for the time.
// Argon2 takes a while, so run it in `tokio::task::spawn_blocking`, and never
// while a lock is held. Use `argon2()` from below, which is cheap for the tests.
//
// Check it:  cargo run -- check sessions_api
// Stuck?     cargo run -- hint sessions_api

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use argon2::{Algorithm, Argon2, Params, Version};
use axum::Router;

pub const COOKIE: &str = "__Host-session";
pub const SESSION_SECONDS: u64 = 8 * 60 * 60;

/// Stands for the database.
#[derive(Default)]
pub struct Db {
    /// email in lower case -> password hash
    pub users: Mutex<HashMap<String, String>>,
    /// SHA-256 of the session id, as hex in lower case -> session
    pub sessions: Mutex<HashMap<String, Session>>,
    /// Seconds. The tests turn this clock.
    pub clock: AtomicU64,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub email: String,
    pub expires: u64,
}

impl Db {
    pub fn now(&self) -> u64 {
        self.clock.load(Ordering::Relaxed)
    }
}

/// Real services use `Argon2::default()`.
pub fn argon2() -> Argon2<'static> {
    Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(64, 1, 1, None).expect("valid costs"),
    )
}

pub fn app(db: Arc<Db>) -> Router {
    todo!("the routes, at {}", db.now())
}
