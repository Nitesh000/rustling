// processes: Starting other programs
//
//     let out = Command::new("git").args(["log", "-1"]).output()?;
//     out.status.success()     // did it end well?
//     out.stdout               // what it printed, as bytes
//
// Each argument reaches the program exactly as it is. There is no shell in
// between, so spaces, quotes and `;` in an argument can't do any harm.
//
// `output` returns `Ok` even if the program failed. Forgetting to look at
// `status` is the most common mistake here.
//
// To send input, start the program with `spawn` and pipes:
//
//     let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
//     let mut stdin = child.stdin.take().unwrap();
//
// A pipe holds only a little data, often 64 KiB. If you write a lot while
// nobody reads the output, the program waits for you and you wait for the
// program, forever. So one thread writes while another one reads. And the
// program sees the end of its input only when `stdin` has been dropped.
//
// YOUR TASK: write `run`.
//
// Check it:  cargo run -- check processes
// Stuck?     cargo run -- hint processes

use std::io;

#[derive(Debug)]
pub enum RunError {
    /// The program could not be started, or talking to it failed.
    Io(io::Error),
    /// The program ran, but it reported a failure. `code` is `None` if it was
    /// stopped from outside.
    Failed { code: Option<i32>, stderr: String },
}

/// Runs a program, sends it `input`, waits for its end, and returns what it
/// printed. Bytes that aren't valid text are replaced by `�`.
///
/// A program may end without reading all of its input. That is not an error.
pub fn run(program: &str, args: &[&str], input: &str) -> Result<String, RunError> {
    todo!("start {program:?} with {args:?} and send {} bytes", input.len())
}
