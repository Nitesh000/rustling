use std::process::Command;

/// Runs the program and returns its exit code, stdout and stderr.
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_main_result")).args(args).output().expect("the program starts");
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).expect("output is text").trim_end().to_string();
    (out.status.code(), text(out.stdout), text(out.stderr))
}

#[test]
fn success() {
    let (code, stdout, stderr) = run(&["1", "2", "-5"]);
    assert_eq!(stdout, "-2", "only the number, so that other programs can read it");
    assert_eq!(stderr, "");
    assert_eq!(code, Some(0));
}

#[test]
fn a_wrong_number() {
    let (code, stdout, stderr) = run(&["1", "two"]);
    assert_eq!(stderr, "error: \"two\" is not a number: invalid digit found in string");
    assert_eq!(stdout, "", "errors go to stderr, stdout is for results");
    assert_eq!(code, Some(1), "scripts look at the exit code to see that something went wrong");
}

#[test]
fn a_sum_that_is_too_large() {
    let (code, stdout, stderr) = run(&["9223372036854775807", "1"]);
    assert_eq!(stderr, "error: the sum is too large");
    assert_eq!(stdout, "");
    assert_eq!(code, Some(1));
}

#[test]
fn no_arguments() {
    let (code, stdout, stderr) = run(&[]);
    assert_eq!(stderr, "usage: main_result NUMBER...");
    assert_eq!(stdout, "", "the usage message is not a result either");
    assert_eq!(code, Some(2), "exit code 2 means that the program was called in a wrong way");
}
