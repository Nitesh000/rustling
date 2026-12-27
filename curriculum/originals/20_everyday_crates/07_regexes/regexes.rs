// regexes: Patterns that match too much
//
// A regular expression describes text. Compiling one is slow, so it is done
// once, in a `LazyLock`:
//
//     static YEAR: LazyLock<Regex> =
//         LazyLock::new(|| Regex::new(r"\b\d{4}\b").expect("valid pattern"));
//
//     YEAR.is_match("in 1999")                       // true
//     YEAR.replace_all("1999 and 2001", "****")      // "**** and ****"
//
// `(?<name>...)` is a named group: `captures["name"]` is what it matched.
//
// The usual regex bug isn't "it finds nothing". It is "it finds more than I
// thought", and nobody notices until strange data arrives.
//
// YOUR TASK: all four patterns look fine at first sight, and most even work for
// the example next to them. Repair them, so that they work for all input.
//
// Check it:  cargo run -- check regexes
// Stuck?     cargo run -- hint regexes

use std::sync::LazyLock;

use regex::Regex;

static ARTICLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Z]{3}-\d{4}").expect("valid pattern"));

static INTERNAL_HOST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9-]+.corp.example$").expect("valid pattern"));

static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"token=.+").expect("valid pattern"));

static REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?<method>[A-Z]+) (?<path>.+) (?<status>\d+)").expect("valid pattern")
});

/// Is the whole text an article number like "ABC-1234", with the digits 0-9?
pub fn is_article(text: &str) -> bool {
    ARTICLE.is_match(text)
}

/// Is this one of our own machines, like "db-1.corp.example"?
pub fn is_internal(host: &str) -> bool {
    INTERNAL_HOST.is_match(host)
}

/// Hides secrets in a log line: "GET /a?token=s3cret" gives "GET /a?token=***".
/// A token ends at a space, a quote or `&`.
pub fn hide_tokens(line: &str) -> String {
    TOKEN.replace_all(line, "token=***").into_owned()
}

/// Reads a line like "GET /index.html 200 12ms": the path and the status, which
/// always has three digits.
pub fn parse_request(line: &str) -> Option<(&str, u16)> {
    let found = REQUEST.captures(line)?;
    let path = found.name("path")?.as_str();
    Some((path, found["status"].parse().ok()?))
}
