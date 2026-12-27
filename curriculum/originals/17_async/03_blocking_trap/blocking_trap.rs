// blocking_trap: One slow password stops everybody
//
// A few threads drive thousands of async tasks. That works because every task
// gives its thread back at each `.await`. Code that calculates for a long time,
// or waits without `.await`, keeps the thread, and all other tasks on it stand
// still. Typical offenders: hashing passwords, `std::thread::sleep`, big files,
// database drivers that aren't async.
//
// When users sign up, the whole server freezes for a moment. Hashing a password
// is slow on purpose, so that attackers can't try many.
//
// YOUR TASK: `hash` is a normal, slow function and has to stay one. Change
// `register` so that other tasks can go on while it runs. If `hash` panics,
// return `RegisterError::HashFailed`. The panic must not reach the caller.
//
// Check it:  cargo run -- check blocking_trap
// Stuck?     cargo run -- hint blocking_trap

#[derive(Debug, PartialEq, Eq)]
pub struct User {
    pub name: String,
    pub password_hash: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegisterError {
    PasswordTooShort,
    HashFailed,
}

pub async fn register(
    name: &str,
    password: &str,
    hash: impl FnOnce(&str) -> String + Send + 'static,
) -> Result<User, RegisterError> {
    if password.chars().count() < 8 {
        return Err(RegisterError::PasswordTooShort);
    }
    let password_hash = hash(password);
    Ok(User { name: name.to_string(), password_hash })
}
