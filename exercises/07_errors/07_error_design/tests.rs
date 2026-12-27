use std::error::Error;
use std::num::ParseIntError;

use error_design::{ParseError, Problem, ProblemKind, Settings, parse};

fn problems(text: &str) -> Vec<Problem> {
    parse(text).expect_err("this file has problems").problems
}

fn at(line: usize, kind: ProblemKind) -> Problem {
    Problem { line: Some(line), kind }
}

fn bad_port(value: &str) -> ProblemKind {
    ProblemKind::BadPort { value: value.to_string(), source: value.parse::<u16>().unwrap_err() }
}

#[test]
fn a_complete_file() {
    let text = "# my server\n\n  host = example.org\nport=8080\n debug =  yes \n";
    assert_eq!(parse(text), Ok(Settings { host: "example.org".to_string(), port: 8080, debug: true }));
}

#[test]
fn defaults() {
    let want = Settings { host: "a".to_string(), port: 80, debug: false };
    assert_eq!(parse("host = a"), Ok(want.clone()));
    assert_eq!(parse("host = a\ndebug = no"), Ok(want));
}

#[test]
fn only_the_first_equals_sign_counts() {
    assert_eq!(parse("host = a=b").map(|s| s.host), Ok("a=b".to_string()));
}

#[test]
fn line_numbers_count_every_line() {
    assert_eq!(
        problems("# comment\n\nhost = a\nnonsense"),
        [at(4, ProblemKind::NoEquals)],
        "comments and empty lines count too, or the number doesn't match the editor"
    );
}

#[test]
fn all_problems_at_once() {
    assert_eq!(
        problems("prot = 1\nport = eighty\ndebug = maybe\nhello"),
        [
            at(1, ProblemKind::UnknownKey("prot".to_string())),
            at(2, bad_port("eighty")),
            at(3, ProblemKind::BadDebug("maybe".to_string())),
            at(4, ProblemKind::NoEquals),
            Problem { line: None, kind: ProblemKind::MissingHost },
        ],
        "people want to repair everything in one go"
    );
}

#[test]
fn duplicates_name_the_first_line() {
    let twice = |key: &str, first_line| ProblemKind::Duplicate { key: key.to_string(), first_line };
    assert_eq!(
        problems("host = a\nport = 1\nport = 2\nport = x\nhost = b"),
        [at(3, twice("port", 2)), at(4, twice("port", 2)), at(5, twice("host", 1))]
    );
    assert_eq!(
        problems("host = a\nport = x\nport = 2"),
        [at(2, bad_port("x")), at(3, twice("port", 2))],
        "a first value that was bad is still the first"
    );
}

#[test]
fn ports_must_fit() {
    for value in ["70000", "-1", ""] {
        assert_eq!(problems(&format!("host = a\nport = {value}")), [at(2, bad_port(value))]);
    }
}

#[test]
fn missing_host() {
    let missing = [Problem { line: None, kind: ProblemKind::MissingHost }];
    assert_eq!(problems(""), missing);
    assert_eq!(problems("host ="), missing, "an empty host is no host");
}

#[test]
fn messages() {
    let error = parse("prot = 1\nport = eighty\ndebug = maybe\nport = 1\nhello").unwrap_err();
    assert_eq!(
        error.to_string(),
        "line 1: unknown setting `prot`\n\
         line 2: `eighty` is not a port number\n\
         line 3: `debug` must be yes or no, not `maybe`\n\
         line 4: `port` was already set in line 2\n\
         line 5: expected `key = value`\n\
         `host` is missing"
    );
}

#[test]
fn the_source_says_why_a_port_is_bad() {
    let ParseError { problems } = parse("host = a\nport = 70000\nx").unwrap_err();
    let source = problems[0].source().expect("a bad port has a source");
    assert!(source.is::<ParseIntError>());
    assert!(problems[1].source().is_none(), "a missing `=` has no other error behind it");
}
