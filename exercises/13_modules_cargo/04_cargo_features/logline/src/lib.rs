//! Formats one line of a log.

use logline_json::quote;

/// `error: disk full`, with the level in red.
pub fn plain(level: &str, message: &str) -> String {
    format!("{}: {message}", paint(level))
}

fn paint(text: &str) -> String {
    format!("\x1b[31m{text}\x1b[0m")
}

/// `{"level":"error","message":"disk full"}`
pub fn json(level: &str, message: &str) -> String {
    format!("{{\"level\":{},\"message\":{}}}", quote(level), quote(message))
}
