use std::io::{self, BufReader, Read};

use log_analyzer::{Report, analyze};

const LOG: &str = "\
2026-03-01T10:00:00Z GET /products?page=1 200 35ms
2026-03-01T10:00:01Z GET / 200 10ms

2026-03-01T10:00:02Z GET /products 500 900ms
Segmentation fault
2026-03-01T10:00:03Z POST /products?page=2&sort=name 201 20ms
2026-03-01T10:00:04Z GET / 404 5ms
";

fn report(log: &str) -> Report {
    analyze(log.as_bytes()).unwrap()
}

/// A log with one request for each duration.
fn timed(millis: impl IntoIterator<Item = u32>) -> Report {
    let lines: Vec<String> =
        millis.into_iter().map(|ms| format!("2026-03-01T10:00:00Z GET / 200 {ms}ms\n")).collect();
    report(&lines.concat())
}

#[test]
fn counts_requests_and_errors() {
    let report = report(LOG);
    assert_eq!(report.requests(), 5);
    assert_eq!(report.server_errors, 1, "404 is a mistake of the client, not of the server");
    assert_eq!(report.millis, [5, 10, 20, 35, 900]);
}

#[test]
fn the_query_does_not_belong_to_the_path() {
    let report = report(LOG);
    assert_eq!(report.paths.get("/products"), Some(&3), "paths: {:?}", report.paths);
    assert_eq!(report.paths.len(), 2);
}

#[test]
fn bad_lines_are_reported_by_number() {
    assert_eq!(report(LOG).bad_lines, [5], "the empty line 3 counts, but it isn't bad");
}

#[test]
fn every_kind_of_bad_line_is_found() {
    let bad = [
        "2026-03-01T10:00:00Z GET / 200",
        "2026-03-01T10:00:00Z GET / 200 5ms extra",
        "2026-03-01T10:00:00Z GET / OK 5ms",
        "2026-03-01T10:00:00Z GET / 600 5ms",
        "2026-03-01T10:00:00Z GET / 99 5ms",
        "2026-03-01T10:00:00Z GET / 200 5",
        "2026-03-01T10:00:00Z GET / 200 5s",
        "2026-03-01T10:00:00Z GET / 200 -5ms",
        "2026-03-01T10:00:00Z GET index.html 200 5ms",
    ];
    for line in bad {
        let report = report(line);
        assert_eq!(report.bad_lines, [1], "this line is bad: {line}");
        assert_eq!(report.requests(), 0, "a bad line must not count as a request: {line}");
        assert_eq!(report.server_errors, 0);
    }
}

#[test]
fn windows_line_endings_are_fine() {
    let report = report(&LOG.replace('\n', "\r\n"));
    assert_eq!((report.requests(), report.bad_lines), (5, vec![5]));
}

#[test]
fn strange_bytes_do_not_stop_the_analysis() {
    let mut log = b"\xFF\xFE broken\n".to_vec();
    log.extend_from_slice(LOG.as_bytes());
    let report = analyze(&log[..]).expect("a byte that isn't text is a bad line, not an error");
    assert_eq!(report.bad_lines, [1, 6]);
    assert_eq!(report.requests(), 5);
}

#[test]
fn reading_errors_are_passed_on() {
    struct Unplugged;
    impl Read for Unplugged {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("the disk was unplugged"))
        }
    }
    let log = BufReader::new(LOG.as_bytes().chain(Unplugged));
    assert!(analyze(log).is_err(), "half a report that looks complete is worse than an error");
}

#[test]
fn top_paths_are_sorted_by_popularity_then_by_name() {
    let log: String = ["/b", "/c", "/a", "/c", "/d"]
        .iter()
        .map(|path| format!("2026-03-01T10:00:00Z GET {path} 200 1ms\n"))
        .collect();
    let report = report(&log);
    assert_eq!(report.top_paths(3), [("/c", 2), ("/a", 1), ("/b", 1)]);
    assert_eq!(report.top_paths(100).len(), 4);
    assert_eq!(report.top_paths(0), []);
}

#[test]
fn percentiles() {
    let hundred = timed((1..=100).rev());
    assert_eq!(hundred.percentile(95), Some(95));
    assert_eq!(hundred.percentile(100), Some(100));
    assert_eq!(hundred.percentile(0), Some(1));
    assert_eq!(timed([10, 20, 30]).percentile(50), Some(20), "3 * 50 / 100, rounded up, is 2");
    assert_eq!(timed([10, 20]).percentile(50), Some(10));
    assert_eq!(timed([7]).percentile(95), Some(7));
    assert_eq!(timed([]).percentile(50), None);
}

#[test]
fn shows_the_report() {
    let expected = "\
Requests:       5
Server errors:  1 (20.0%)
Median time:    20ms
95% within:     900ms
Bad lines:      1
Top paths:
       3  /products
       2  /
";
    assert_eq!(report(LOG).to_string(), expected);
}

#[test]
fn shows_an_empty_report() {
    assert_eq!(report("").to_string(), "Requests:       0\nBad lines:      0\n");
}
