// ports_adapters: The core doesn't know the database (one possible solution)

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
        let email = email.trim().to_lowercase();
        if !matches!(email.split_once('@'), Some((before, after)) if !before.is_empty() && !after.is_empty()) {
            return Err(SignupError::InvalidEmail);
        }
        let user = User { email, name: name.to_string() };
        // No `find` before `add`: somebody else could sign up in between. Only the
        // storage can decide this in one step.
        self.users.add(&user).map_err(|error| match error {
            StoreError::EmailTaken => SignupError::EmailTaken,
            StoreError::Other(_) => SignupError::TryAgainLater,
        })?;
        // The user exists now. An error here would claim the opposite.
        let welcomed = self.mailer.send(&user.email, &format!("Welcome, {name}!")).is_ok();
        Ok(Signup { user, welcomed })
    }
}
