// secrets_config: Keep secrets secret (one possible solution)

use secrecy::{ExposeSecret, SecretString};

#[derive(Debug)]
pub struct Config {
    port: u16,
    database_url: SecretString,
    api_key: SecretString,
}

impl Config {
    /// Reads the settings with `get`, which is
    /// `|name| std::env::var(name).ok()` in the real program.
    pub fn load(get: impl Fn(&str) -> Option<String>) -> Result<Config, Vec<String>> {
        // For all variables alike: `PORT=` in a file means "not set".
        let get = |name: &str| get(name).filter(|value| !value.is_empty());

        let port = match get("PORT") {
            Some(text) => text
                .parse()
                .map_err(|e| format!("PORT: {text:?} is not a port: {e}")),
            None => Ok(8080),
        };
        let database_url = secret(&get, "DATABASE_URL").and_then(|url| {
            if url.expose_secret().starts_with("postgres://") {
                Ok(url)
            } else {
                // Without the value: the address contains a password.
                Err("DATABASE_URL: this is not a postgres:// address".to_string())
            }
        });
        let api_key = secret(&get, "API_KEY");

        match (port, database_url, api_key) {
            (Ok(port), Ok(database_url), Ok(api_key)) => Ok(Config {
                port,
                database_url,
                api_key,
            }),
            (port, url, key) => Err([port.err(), url.err(), key.err()]
                .into_iter()
                .flatten()
                .collect()),
        }
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// For the database client only.
    pub fn database_url(&self) -> &str {
        self.database_url.expose_secret()
    }

    /// For the HTTP client only.
    pub fn api_key(&self) -> &str {
        self.api_key.expose_secret()
    }
}

/// The value of `name`, or the content of the file that `name_FILE` points to.
fn secret(get: &impl Fn(&str) -> Option<String>, name: &str) -> Result<SecretString, String> {
    if let Some(value) = get(name) {
        return Ok(value.into());
    }
    let missing = || format!("{name} is missing: set {name} or {name}_FILE");
    let path = get(&format!("{name}_FILE")).ok_or_else(missing)?;
    // The path is no secret, and it is what people need to repair this.
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("{name}_FILE: can't read {path}: {e}"))?;
    match text.trim_end() {
        "" => Err(format!("{name}_FILE: {path} is empty")),
        value => Ok(value.into()),
    }
}
