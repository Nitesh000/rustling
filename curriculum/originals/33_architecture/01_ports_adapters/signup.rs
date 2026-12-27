// ports_adapters: The core doesn't know the database
//
// The rules of a business live longer than its database. So the core (also
// called the domain) says what it needs, as traits. These are the "ports".
// The code for SQLite, email and HTTP comes from outside and fits into them.
// These are the "adapters":
//
//     signup.rs         core: rules only, no SQL
//     lib.rs            ports: `Users` and `Mailer`
//     sqlite_users.rs   adapter: `Users` for SQLite
//
// The dependency points inwards. The adapter knows the core, never the other
// way round. That is why the tests can run the core without any database.
//
// YOUR TASK: write `sign_up` here, and the adapter in sqlite_users.rs.
//
// Check it:  cargo run -- check ports_adapters
// Stuck?     cargo run -- hint ports_adapters

use crate::{Mailer, StoreError, User, Users};

/// The core works with everything that fits into the ports.
pub struct SignupService<U, M> {
    pub users: U,
    pub mailer: M,
}

#[derive(Debug, PartialEq)]
pub struct Signup {
    pub user: User,
    /// Otherwise somebody has to send the welcome message again later.
    pub welcomed: bool,
}

#[derive(Debug, PartialEq)]
pub enum SignupError {
    InvalidEmail,
    EmailTaken,
    /// Something technical. The user gets no details.
    TryAgainLater,
}

impl<U: Users, M: Mailer> SignupService<U, M> {
    /// The rules:
    /// - `" Ada@Example.org "` is stored as `ada@example.org`.
    /// - There has to be text before and after the first `@`.
    /// - The new user gets the message `Welcome, NAME!`. If that fails, the user
    ///   stays signed up all the same.
    pub fn sign_up(&mut self, email: &str, name: &str) -> Result<Signup, SignupError> {
        // TODO
        let _ = StoreError::EmailTaken;
        todo!("sign up {name} with {email}")
    }
}
