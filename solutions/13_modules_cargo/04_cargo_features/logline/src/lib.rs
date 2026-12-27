//! Formats one line of a log.

/// `error: disk full`, with the level in red if the feature `color` is on.
pub fn plain(level: &str, message: &str) -> String {
    format!("{}: {message}", paint(level))
}

fn paint(text: &str) -> String {
    // Both branches are always compiled, so neither can break unnoticed.
    if cfg!(feature = "color") { format!("\x1b[31m{text}\x1b[0m") } else { text.to_string() }
}

/// `{"level":"error","message":"disk full"}`
// `cfg!` isn't enough here: without the feature there is no crate to call.
#[cfg(feature = "json")]
pub fn json(level: &str, message: &str) -> String {
    // The import lives in here. At the top it would need a `#[cfg]` of its own.
    use logline_json::quote;
    format!("{{\"level\":{},\"message\":{}}}", quote(level), quote(message))
}
