// log_analyzer: What happened on the server?
//
// Time for something useful: a tool that reads the log of a web server and
// says what is popular, what is slow and what is broken. A line looks like this:
//
//     2026-03-01T10:00:00Z GET /products?page=2 200 35ms
//
// Real logs are large and dirty. They can have gigabytes, so read them line by
// line and never as a whole. They contain broken lines, and bytes that aren't
// valid text. One bad line must not stop the analysis.
//
// YOUR TASK: write `analyze`, the methods of `Report`, and its `Display`. The
// rules are in the comments. Add as many private helpers as you like.
//
// main.rs turns this into a program. Try it on a log of your own:
//
//     cd exercises
//     cargo run -p log_analyzer --bin log_analyzer_cli -- access.log
//
// Check it:  cargo run -- check log_analyzer
// Stuck?     cargo run -- hint log_analyzer

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, BufRead};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Requests per path. The path is what comes before the `?`.
    pub paths: BTreeMap<String, usize>,
    /// How many requests had a status from 500 to 599.
    pub server_errors: usize,
    /// How long each request took, in milliseconds, shortest first.
    pub millis: Vec<u32>,
    /// The numbers of all lines that we can't read. The first line is number 1.
    pub bad_lines: Vec<usize>,
}

/// Reads a whole log.
///
/// - A good line has exactly five parts: time, method, path, status and
///   duration. The status is a number from 100 to 599, the path starts with
///   `/`, and the duration is a whole number followed by `ms`.
/// - Lines with only white space are skipped, but they have a number too.
/// - Lines may end with "\n" or "\r\n".
/// - Bytes that aren't valid text spoil at most their own line.
/// - An error while reading is returned.
pub fn analyze(input: impl BufRead) -> io::Result<Report> {
    let _ = input;
    todo!("read the log line by line")
}

impl Report {
    /// The number of good lines.
    pub fn requests(&self) -> usize {
        todo!("count the requests of {self:?}")
    }

    /// The `n` paths with the most requests, most popular first. Paths with the
    /// same number of requests are in alphabetical order.
    pub fn top_paths(&self, n: usize) -> Vec<(&str, usize)> {
        todo!("find the top {n}")
    }

    /// The time that `percent` percent of all requests stayed within. With 100
    /// requests, `percentile(95)` is the 95th fastest. In general it is the
    /// request number `requests * percent / 100`, rounded up, and at least the
    /// first. `None` if there are no requests.
    pub fn percentile(&self, percent: usize) -> Option<u32> {
        todo!("find the {percent}th percentile")
    }
}

/// Shows the report for people:
///
/// ```text
/// Requests:       5
/// Server errors:  1 (20.0%)
/// Median time:    20ms
/// 95% within:     900ms
/// Bad lines:      1
/// Top paths:
///        3  /products
///        2  /
/// ```
///
/// There are at most five top paths, and the number has a width of eight.
/// Without any requests there are only the lines "Requests" and "Bad lines".
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!("show the report")
    }
}
