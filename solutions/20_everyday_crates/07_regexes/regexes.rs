// regexes: Patterns that match too much (one possible solution)

use std::sync::LazyLock;

use regex::Regex;

// `^` and `$` turn "contains" into "is". `\d` would match all Unicode digits.
static ARTICLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Z]{3}-[0-9]{4}$").expect("valid pattern"));

// A dot means "any character", `\.` means a dot.
static INTERNAL_HOST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9-]+\.corp\.example$").expect("valid pattern"));

// `.+` runs to the end of the line. Say what may be inside of a token instead.
static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"token=[^\s&"]+"#).expect("valid pattern"));

// `\S+` can't jump over a space, so the parts stay in their columns. The `\b`
// at the end refuses a fourth digit.
static REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<method>[A-Z]+) (?<path>\S+) (?<status>[0-9]{3})\b").expect("valid pattern")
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
