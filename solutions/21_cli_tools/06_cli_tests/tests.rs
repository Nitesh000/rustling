// cli_tests: Test the whole program (one possible solution)

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn prints_the_sum_and_nothing_else() {
    // An exact stdout: `$(cli_tests price)` in a script must be a number.
    cargo_bin_cmd!("cli_tests")
        .arg("price")
        .write_stdin("name,price\ntea,4\nmilk,\ncredit,-1\n")
        .assert()
        .success()
        .stdout("3\n")
        .stderr("");
}

#[test]
fn a_file_goes_before_stdin() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("shop.csv");
    std::fs::write(&file, "price\n5\n6").unwrap(); // no line end at the end
    cargo_bin_cmd!("cli_tests")
        .arg("price")
        .arg(&file)
        .write_stdin("price\n1000\n")
        .assert()
        .success()
        .stdout("11\n");
}

/// Bad input: code 1, a message on stderr, and nothing on stdout.
#[track_caller]
fn check_bad_input(input: &str, message: &str) {
    cargo_bin_cmd!("cli_tests")
        .arg("price")
        .write_stdin(input)
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains(message));
}

#[test]
fn bad_input() {
    check_bad_input("price\n5\nfree\n", "line 3: free");
    check_bad_input("name\ntea\n", "no column price");
    check_bad_input("", "empty");
}

#[test]
fn a_missing_file_is_named() {
    let dir = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("cli_tests")
        .arg("price")
        .arg(dir.path().join("nowhere.csv"))
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("nowhere.csv"));
}

#[test]
fn wrong_arguments_explain_the_usage() {
    for args in [&[][..], &["price", "a.csv", "b.csv"]] {
        cargo_bin_cmd!("cli_tests")
            .args(args)
            .assert()
            .code(2)
            .stdout("")
            .stderr(contains("usage").and(contains("COLUMN")));
    }
}
