// cli_tests: Test the whole program
//
// Scripts depend on your tool: on its output, on its exit code, and on errors
// going to stderr and not to stdout. Unit tests don't see any of this. The
// crate `assert_cmd` starts the real program:
//
//     cargo_bin_cmd!("cli_tests")
//         .arg("price")
//         .write_stdin("price\n5\n")
//         .assert()
//         .success()                 // or .failure(), or .code(2)
//         .stdout("5\n")             // or a predicate, see below
//         .stderr("");
//
// `predicates` describes a text: `.stderr(contains("no column"))`.
//
// YOUR TASK: cli_tests.rs is correct. Read the comment at its top. We also have
// versions of it with a bug in each. Write tests that pass on the correct
// program and fail on every bug.
//
// Check it:  cargo run -- check cli_tests
// Stuck?     cargo run -- hint cli_tests

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;

#[test]
fn adds_a_column_from_stdin() {
    cargo_bin_cmd!("cli_tests").arg("price").write_stdin("name,price\ntea,4\nmilk,2\n").assert().success();
}

#[test]
fn an_unknown_column_fails() {
    cargo_bin_cmd!("cli_tests")
        .arg("weight")
        .write_stdin("name,price\ntea,4\n")
        .assert()
        .stderr(contains("weight"));
}

// TODO: more tests, and more checks. A file for a test: `tempfile::tempdir()`.
