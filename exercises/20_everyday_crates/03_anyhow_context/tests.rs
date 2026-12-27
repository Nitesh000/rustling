use std::fs;
use std::io;
use std::num::ParseIntError;

use anyhow_context::{Settings, load};

/// Loads a file with this text. Returns the path as well.
fn load_text(text: &str) -> (String, anyhow::Result<Settings>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.conf");
    fs::write(&path, text).unwrap();
    (path.display().to_string(), load(&path))
}

/// Checks the whole chain of messages behind the first one.
#[track_caller]
fn check_error(text: &str, want: &str) -> anyhow::Error {
    let (path, result) = load_text(text);
    let err = result.expect_err("this file is broken");
    assert_eq!(
        format!("{err:#}"),
        format!("can't load the settings from {path}: {want}"),
        "the reader must see which file, which place, and what is wrong"
    );
    err
}

#[test]
fn good_files_still_load() {
    let (_, s) = load_text("port = 8080\n\nworkers=2\n");
    assert_eq!(s.unwrap(), Settings { port: 8080, workers: 2 });
    let (_, s) = load_text("port = 80");
    assert_eq!(s.unwrap(), Settings { port: 80, workers: 4 });
}

#[test]
fn a_missing_file_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nowhere.conf");
    let err = load(&path).expect_err("the file doesn't exist");
    assert_eq!(err.to_string(), format!("can't load the settings from {}", path.display()));
    let cause = err.root_cause().downcast_ref::<io::Error>();
    assert_eq!(
        cause.map(|e| e.kind()),
        Some(io::ErrorKind::NotFound),
        "add context to the io::Error, don't replace it: the caller may want to look at it"
    );
}

#[test]
fn a_bad_number_names_line_and_key() {
    let err = check_error("workers = 2\n\nport = 80a\n", "line 3: port: invalid digit found in string");
    assert!(err.root_cause().is::<ParseIntError>(), "keep the original error at the end of the chain");
    check_error("port = 80\nworkers = many", "line 2: workers: invalid digit found in string");
    check_error("port = 70000", "line 1: port: number too large to fit in target type");
}

#[test]
fn a_line_without_equals_sign() {
    check_error("port = 80\nworkers 4", "line 2: expected `key = value`");
}

#[test]
fn an_unknown_key() {
    check_error("prot = 80", "line 1: unknown key `prot`");
}

#[test]
fn rules_for_the_whole_file() {
    check_error("workers = 2", "port is missing");
    check_error("port = 80\nworkers = 0", "workers must be at least 1");
}
