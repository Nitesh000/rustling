// error_design: A settings file with good errors (one possible solution)

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Required.
    pub host: String,
    /// 80 if it is missing.
    pub port: u16,
    /// `yes` or `no`. False if it is missing.
    pub debug: bool,
}

/// One problem and where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// Counted from 1. None if the problem has no line, like a missing setting.
    pub line: Option<usize>,
    pub kind: ProblemKind,
}

/// The comments show the messages.
#[derive(Debug, Clone, PartialEq)]
pub enum ProblemKind {
    /// expected `key = value`
    NoEquals,
    /// unknown setting `prot`
    UnknownKey(String),
    /// `port` was already set in line 2
    Duplicate { key: String, first_line: usize },
    /// `eighty` is not a port number
    BadPort { value: String, source: ParseIntError },
    /// `debug` must be yes or no, not `maybe`
    BadDebug(String),
    /// `host` is missing
    MissingHost,
}

/// All problems of a file, in the order of the lines. Problems without a line
/// come last. There is always at least one.
#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub problems: Vec<Problem>,
}

impl fmt::Display for ProblemKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ProblemKind::NoEquals => write!(f, "expected `key = value`"),
            ProblemKind::UnknownKey(key) => write!(f, "unknown setting `{key}`"),
            ProblemKind::Duplicate { key, first_line } => {
                write!(f, "`{key}` was already set in line {first_line}")
            }
            ProblemKind::BadPort { value, .. } => write!(f, "`{value}` is not a port number"),
            ProblemKind::BadDebug(value) => write!(f, "`debug` must be yes or no, not `{value}`"),
            ProblemKind::MissingHost => write!(f, "`host` is missing"),
        }
    }
}

impl fmt::Display for Problem {
    /// "line 3: " if there is a line, and then the message.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(line) = self.line {
            write!(f, "line {line}: ")?;
        }
        write!(f, "{}", self.kind)
    }
}

impl fmt::Display for ParseError {
    /// One problem per line, without a line break at the end.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, problem) in self.problems.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{problem}")?;
        }
        Ok(())
    }
}

impl Error for Problem {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.kind {
            ProblemKind::BadPort { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl Error for ParseError {}

/// Understands one line and stores its value. Because it handles a single
/// line, it can use `?` and `return` freely, and `parse` collects the results.
fn parse_line<'a>(
    line: &'a str,
    number: usize,
    seen: &mut HashMap<&'a str, usize>,
    settings: &mut Settings,
) -> Result<(), ProblemKind> {
    let (key, value) = line.split_once('=').ok_or(ProblemKind::NoEquals)?;
    let (key, value) = (key.trim(), value.trim());
    if !["host", "port", "debug"].contains(&key) {
        return Err(ProblemKind::UnknownKey(key.to_string()));
    }
    // Remember the key before we look at the value, so that a bad value counts
    // as the first one too.
    if let Some(&first_line) = seen.get(key) {
        return Err(ProblemKind::Duplicate { key: key.to_string(), first_line });
    }
    seen.insert(key, number);
    match key {
        "host" => settings.host = value.to_string(),
        "port" => {
            settings.port = value
                .parse()
                .map_err(|source| ProblemKind::BadPort { value: value.to_string(), source })?;
        }
        _ => {
            settings.debug = match value {
                "yes" => true,
                "no" => false,
                _ => return Err(ProblemKind::BadDebug(value.to_string())),
            };
        }
    }
    Ok(())
}

/// Reads a settings file. Either everything is right, or you get all problems
/// at once. A line has at most one problem.
///
/// A known setting that appears a second time is a `Duplicate`, whatever its
/// value is. If the first one had a bad value, it still counts as the first.
/// An empty host (`host =`) counts as missing.
pub fn parse(text: &str) -> Result<Settings, ParseError> {
    let mut settings = Settings { host: String::new(), port: 80, debug: false };
    let mut seen = HashMap::new();
    let mut problems = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // No `?` here: one bad line must not hide the next ones.
        if let Err(kind) = parse_line(line, i + 1, &mut seen, &mut settings) {
            problems.push(Problem { line: Some(i + 1), kind });
        }
    }
    if settings.host.is_empty() {
        problems.push(Problem { line: None, kind: ProblemKind::MissingHost });
    }
    if problems.is_empty() { Ok(settings) } else { Err(ParseError { problems }) }
}
