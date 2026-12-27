// log_analyzer: What happened on the server? (one possible solution)

use std::cmp::Reverse;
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

/// One good line. It borrows from the line, so nothing is copied.
struct Request<'a> {
    path: &'a str,
    status: u16,
    millis: u32,
}

/// `None` if the line doesn't look as it should.
fn parse_line(line: &str) -> Option<Request<'_>> {
    // The iterator has to give exactly five parts, so we ask for a sixth one.
    let mut parts = line.split_whitespace();
    let (_time, _method) = (parts.next()?, parts.next()?);
    let (target, status, duration) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || !target.starts_with('/') {
        return None;
    }
    let path = target.split_once('?').map_or(target, |(path, _query)| path);
    let status = status.parse().ok().filter(|status| (100..600).contains(status))?;
    let millis = duration.strip_suffix("ms")?.parse().ok()?;
    Some(Request { path, status, millis })
}

/// Reads a whole log.
pub fn analyze(mut input: impl BufRead) -> io::Result<Report> {
    let mut report = Report::default();
    let mut buffer = Vec::new(); // used again for every line
    let mut number = 0;
    // `input.lines()` would return an error at the first byte that isn't text.
    while input.read_until(b'\n', &mut buffer)? > 0 {
        number += 1;
        let line = String::from_utf8_lossy(&buffer);
        if let Some(request) = parse_line(&line) {
            report.add(&request);
        } else if !line.trim().is_empty() {
            report.bad_lines.push(number);
        }
        buffer.clear();
    }
    report.millis.sort_unstable();
    Ok(report)
}

impl Report {
    fn add(&mut self, request: &Request) {
        // `entry` would need a new `String` for every request. Most paths are
        // already known, so this saves millions of copies.
        match self.paths.get_mut(request.path) {
            Some(count) => *count += 1,
            None => {
                self.paths.insert(request.path.to_string(), 1);
            }
        }
        if request.status >= 500 {
            self.server_errors += 1;
        }
        self.millis.push(request.millis);
    }

    /// The number of good lines.
    pub fn requests(&self) -> usize {
        self.millis.len()
    }

    /// The `n` paths with the most requests, most popular first. Paths with the
    /// same number of requests are in alphabetical order.
    pub fn top_paths(&self, n: usize) -> Vec<(&str, usize)> {
        let mut all: Vec<(&str, usize)> =
            self.paths.iter().map(|(path, &count)| (path.as_str(), count)).collect();
        // The map is in alphabetical order, and `sort_by_key` keeps the order
        // of equal elements. `sort_unstable_by_key` wouldn't.
        all.sort_by_key(|&(_, count)| Reverse(count));
        all.truncate(n);
        all
    }

    /// The time that `percent` percent of all requests stayed within.
    pub fn percentile(&self, percent: usize) -> Option<u32> {
        let number = (self.requests() * percent).div_ceil(100).max(1);
        self.millis.get(number - 1).copied()
    }
}

/// Shows the report for people.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let requests = self.requests();
        writeln!(f, "Requests:       {requests}")?;
        // Without requests there is no median, and the share of errors would be
        // 0 divided by 0.
        if let (Some(median), Some(p95)) = (self.percentile(50), self.percentile(95)) {
            let share = 100.0 * self.server_errors as f64 / requests as f64;
            writeln!(f, "Server errors:  {} ({share:.1}%)", self.server_errors)?;
            writeln!(f, "Median time:    {median}ms")?;
            writeln!(f, "95% within:     {p95}ms")?;
        }
        writeln!(f, "Bad lines:      {}", self.bad_lines.len())?;
        if requests > 0 {
            writeln!(f, "Top paths:")?;
            for (path, count) in self.top_paths(5) {
                writeln!(f, "{count:>8}  {path}")?;
            }
        }
        Ok(())
    }
}
