// blocking_trap: One slow password stops everybody (one possible solution)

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

    // The other thread may outlive this function, so it needs its own copy.
    let password = password.to_string();
    // Tokio keeps a separate pool of threads for work that blocks. A plain
    // `tokio::spawn` would only move the problem to another async thread.
    let password_hash = tokio::task::spawn_blocking(move || hash(&password))
        .await
        .map_err(|_| RegisterError::HashFailed)?;
    Ok(User { name: name.to_string(), password_hash })
}
