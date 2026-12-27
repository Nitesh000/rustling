// secrets_config: Keep secrets secret
//
// Services get their settings from environment variables. Two rules save you
// from bad surprises:
//
//   - Fail at the start, with all problems at once. Nobody wants to restart a
//     service five times to find five missing variables. And no silent default
//     for a password: it would run in production one day.
//   - Secrets must not show up in logs. The type `SecretString` of the crate
//     `secrecy` helps: `{:?}` hides it, and reading it takes a visible call:
//
//         let password = SecretString::from("hunter2");
//         format!("{password:?}")        // SecretBox<str>([REDACTED])
//         password.expose_secret()       // "hunter2"
//
// YOUR TASK: repair `Config`.
//
// 1. `PORT` is optional, the default is 8080. `DATABASE_URL` and `API_KEY` are
//    required. An empty value counts as missing.
// 2. Docker and Kubernetes deliver secrets as files. If `API_KEY` is not set
//    but `API_KEY_FILE` is, the secret is the content of that file, without
//    the line break at the end. The same goes for `DATABASE_URL`.
// 3. `load` returns every problem, one message each, in the order PORT,
//    DATABASE_URL, API_KEY. Each message names its variable.
// 4. No secret appears in `{:?}` or in a message.
//
// Check it:  cargo run -- check secrets_config
// Stuck?     cargo run -- hint secrets_config

#[derive(Debug)]
pub struct Config {
    port: u16,
    database_url: String,
    api_key: String,
}

impl Config {
    /// Reads the settings with `get`, which is
    /// `|name| std::env::var(name).ok()` in the real program.
    pub fn load(get: impl Fn(&str) -> Option<String>) -> Result<Config, Vec<String>> {
        let port = match get("PORT") {
            Some(text) => text.parse().map_err(|e| vec![format!("PORT: {e}")])?,
            None => 8080,
        };
        let database_url =
            get("DATABASE_URL").ok_or(vec!["DATABASE_URL is missing".to_string()])?;
        if !database_url.starts_with("postgres://") {
            return Err(vec![format!(
                "DATABASE_URL: {database_url} is not a postgres:// address"
            )]);
        }
        let api_key = get("API_KEY").unwrap_or("changeme".to_string());
        Ok(Config {
            port,
            database_url,
            api_key,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// For the database client only.
    pub fn database_url(&self) -> &str {
        &self.database_url
    }

    /// For the HTTP client only.
    pub fn api_key(&self) -> &str {
        &self.api_key
    }
}
