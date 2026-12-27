// error_design: A settings file with good errors
//
// You know good errors from the Rust compiler: they say where the problem is,
// what is wrong, and often how to repair it. They also show all problems, not
// only the first. In this project you build errors like that.
//
// The settings file has one setting per line:
//
//     # comments and empty lines are ignored
//     host = example.org
//     port = 8080
//     debug = yes
//
// Spaces at both ends of a line and around the first `=` don't matter.
//
// YOUR TASK: write `parse` and the messages in `Display`. The comments below
// are the specification.
//
// Check it:  cargo run -- check error_design
// Stuck?     cargo run -- hint error_design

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

impl fmt::Display for Problem {
    /// "line 3: " if there is a line, and then the message.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO
        write!(f, "something is wrong")
    }
}

impl fmt::Display for ParseError {
    /// One problem per line, without a line break at the end.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO
        write!(f, "{} problems", self.problems.len())
    }
}

impl Error for Problem {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // TODO: one kind of problem has a source.
        None
    }
}

impl Error for ParseError {}

/// Reads a settings file. Either everything is right, or you get all problems
/// at once. A line has at most one problem.
///
/// A known setting that appears a second time is a `Duplicate`, whatever its
/// value is. If the first one had a bad value, it still counts as the first.
/// An empty host (`host =`) counts as missing.
pub fn parse(text: &str) -> Result<Settings, ParseError> {
    // TODO
    todo!("read {} lines", text.lines().count())
}
