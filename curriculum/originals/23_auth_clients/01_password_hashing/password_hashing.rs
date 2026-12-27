// password_hashing: When the database leaks
//
// Sooner or later somebody copies a user table. If it holds passwords, or a
// fast hash like SHA-256, most of them are known the same day: a graphics card
// tries billions of SHA-256 hashes per second. Argon2 is slow on purpose, and
// needs a lot of memory for every single try.
//
//     argon2.hash_password(password.as_bytes())?.to_string()
//     // $argon2id$v=19$m=19456,t=2,p=1$<random salt>$<hash>
//
// The text has everything in it that is needed to check a password later: the
// cost (m = memory in KiB, t = rounds) and the salt. The salt is random, so two
// users with the same password have different hashes.
//
// Real services use `Argon2::default()` or more. That takes about a second in
// a debug build, so our tests pass in an Argon2 with a very small cost.
//
// YOUR TASK: write the four functions. Two traps:
// - A login for an unknown name must take as long as one with a wrong password.
//   Otherwise the clock tells an attacker who has an account.
// - When you raise the cost, old hashes stay cheap. The only moment when you
//   can replace them is a login, because then you know the password.
//
// Check it:  cargo run -- check password_hashing
// Stuck?     cargo run -- hint password_hashing

use argon2::Argon2;
use argon2::password_hash::Error;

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
        todo!("hash {} bytes", password.len())
    }

    /// A wrong password is `Ok(false)`. A broken `stored` text is an error,
    /// because somebody has to look into that.
    pub fn matches(&self, password: &str, stored: &str) -> Result<bool, Error> {
        todo!("compare {} bytes with {stored}", password.len())
    }

    /// Was `stored` made with less memory or fewer rounds than `self.argon2` uses?
    pub fn is_outdated(&self, stored: &str) -> Result<bool, Error> {
        todo!("look at the costs in {stored}")
    }

    /// `stored` is None if there is no such user.
    pub fn login(&self, stored: Option<&str>, password: &str) -> Result<Login, Error> {
        todo!("check {} bytes against {stored:?} or {}", password.len(), self.dummy)
    }
}
