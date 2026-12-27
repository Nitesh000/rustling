// You don't need to edit this file.

mod signup;
mod sqlite_users;

pub use signup::{Signup, SignupError, SignupService};
pub use sqlite_users::SqliteUsers;

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub email: String,
    pub name: String,
}

/// Port: where users are kept.
pub trait Users {
    fn add(&mut self, user: &User) -> Result<(), StoreError>;
    fn find(&self, email: &str) -> Result<Option<User>, StoreError>;
}

/// What can go wrong, in words that make sense for every kind of storage.
#[derive(Debug, PartialEq)]
pub enum StoreError {
    EmailTaken,
    /// The text is for the log, not for the user.
    Other(String),
}

/// Port: how messages reach people.
pub trait Mailer {
    fn send(&mut self, to: &str, text: &str) -> Result<(), String>;
}
