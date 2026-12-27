use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use processes::{RunError, run};

const WORKER: &str = env!("CARGO_BIN_EXE_processes_worker");

/// Calls `run`, but gives up when it hangs.
fn run_worker(args: &'static [&'static str], input: String) -> Result<String, RunError> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || sender.send(run(WORKER, args, &input)));
    match receiver.recv_timeout(Duration::from_secs(10)) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("`run` panicked, see above"),
        Err(mpsc::RecvTimeoutError::Timeout) => panic!(
            "`run` hangs. Was `stdin` dropped after writing? Does somebody read the output meanwhile?"
        ),
    }
}

#[test]
fn returns_what_the_program_printed() {
    let text = run_worker(&["shout"], "hello".into()).unwrap();
    assert_eq!(text, "HELLO");
}

#[test]
fn arguments_arrive_unchanged() {
    let text = run_worker(&["show", "two words", "a;b", "", "\"x\""], String::new()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines, ["[two words]", "[a;b]", "[]", "[\"x\"]"]);
}

#[test]
fn a_failure_is_an_error_with_the_reason() {
    match run_worker(&["fail"], String::new()) {
        Err(RunError::Failed { code, stderr }) => {
            assert_eq!(code, Some(3));
            assert_eq!(stderr.trim(), "no such table");
        }
        other => panic!("the program ended with code 3, but `run` returned {other:?}"),
    }
}

#[test]
fn a_missing_program_is_an_error() {
    let result = run("rustling-there-is-no-such-program", &[], "");
    assert!(matches!(result, Err(RunError::Io(_))), "got {result:?}");
}

#[test]
fn a_lot_of_data_does_not_block() {
    let input = "x".repeat(2_000_000);
    let text = run_worker(&["shout"], input).unwrap();
    assert_eq!(text.len(), 2_000_000);
}

#[test]
fn a_program_may_ignore_its_input() {
    let text = run_worker(&["ignore"], "x".repeat(2_000_000));
    assert!(
        matches!(&text, Ok(t) if t.trim() == "done"),
        "the program was happy without reading its input, but `run` returned {text:?}",
    );
    let failed = run_worker(&["fail"], "x".repeat(2_000_000));
    assert!(matches!(failed, Err(RunError::Failed { code: Some(3), .. })), "got {failed:?}");
}
