// password_hashing: When the database leaks (one possible solution)

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{Error, PasswordHasher, PasswordVerifier};
use argon2::{Argon2, Params};

pub struct Passwords {
    argon2: Argon2<'static>,
    /// The hash of some password that nobody has.
    dummy: String,
}

#[derive(Debug, PartialEq)]
pub enum Login {
    Denied,
    /// The password is right. `new_hash` is there if the stored hash was made
    /// with a lower memory cost or fewer rounds than we use today. Save it.
    Welcome {
        new_hash: Option<String>,
    },
}

impl Passwords {
    pub fn new(argon2: Argon2<'static>) -> Result<Passwords, Error> {
        let mut passwords = Passwords { argon2, dummy: String::new() };
        passwords.dummy = passwords.hash("nobody has this password")?;
        Ok(passwords)
    }

    /// The text to store for a new password.
    pub fn hash(&self, password: &str) -> Result<String, Error> {
        // This also makes a new random salt.
        Ok(self.argon2.hash_password(password.as_bytes())?.to_string())
    }

    /// A wrong password is `Ok(false)`. A broken `stored` text is an error,
    /// because somebody has to look into that.
    pub fn matches(&self, password: &str, stored: &str) -> Result<bool, Error> {
        let hash = PasswordHash::new(stored)?;
        // Never compare the texts with `==`: the salt differs, and `==` stops at
        // the first different byte, which leaks how much was right.
        match self.argon2.verify_password(password.as_bytes(), &hash) {
            Ok(()) => Ok(true),
            Err(Error::PasswordInvalid) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Was `stored` made with less memory or fewer rounds than `self.argon2` uses?
    pub fn is_outdated(&self, stored: &str) -> Result<bool, Error> {
        let old = Params::try_from(&PasswordHash::new(stored)?)?;
        let now = self.argon2.params();
        Ok(old.m_cost() < now.m_cost() || old.t_cost() < now.t_cost())
    }

    /// `stored` is None if there is no such user.
    pub fn login(&self, stored: Option<&str>, password: &str) -> Result<Login, Error> {
        let Some(stored) = stored else {
            // The result doesn't matter, only the time it takes.
            self.matches(password, &self.dummy)?;
            return Ok(Login::Denied);
        };
        if !self.matches(password, stored)? {
            return Ok(Login::Denied);
        }
        let new_hash = if self.is_outdated(stored)? { Some(self.hash(password)?) } else { None };
        Ok(Login::Welcome { new_hash })
    }
}
