// Runs a test with loom and turns what it finds into a readable message. You
// don't need to edit this.
//
// When loom finds a bug in the middle of a run, cleaning up often panics again,
// and that would end all tests at once. So every loom test runs in a process of
// its own, which stops at the first problem.

use std::process::{Command, exit};

const CHILD: &str = "RUSTLING_LOOM_CHILD";

/// Tries `test` with every order of events that the memory model allows.
pub fn check<F: Fn() + Send + Sync + 'static>(test: F) {
    if std::env::var_os(CHILD).is_some() {
        std::panic::set_hook(Box::new(|info| {
            eprintln!("{info}");
            exit(1);
        }));
        let mut model = loom::model::Builder::new();
        // With three threads there are too many orders to try them all. Three
        // forced switches per run are enough to find nearly all bugs.
        model.preemption_bound = Some(3);
        model.check(test);
        return;
    }

    // `tests::name_of_the_test::{{closure}}`
    let name = std::any::type_name::<F>().split("::").nth(1).expect("the closure is inside a test");
    let program = std::env::current_exe().expect("the path of the test program");
    let output = Command::new(program)
        .args([name, "--exact", "--nocapture"])
        .env(CHILD, "1")
        .output()
        .expect("the test program can start itself");
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        let meaning = if message.contains("Causality violation") {
            "Two threads use the same value, and nothing makes one wait until the other has finished. Look at the orderings."
        } else if message.contains("deadlock;") {
            "All threads sleep, and nobody is left to wake them up."
        } else if message.contains("maximum number of branches") {
            "A loop never ends."
        } else {
            "This happens in one of the possible orders of events."
        };
        panic!("loom found a problem: {meaning}\n{message}");
    }
}
