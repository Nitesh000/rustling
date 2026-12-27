// processes: Starting other programs (one possible solution)

use std::io::{self, ErrorKind, Write};
use std::process::{Command, Stdio};
use std::thread;

#[derive(Debug)]
pub enum RunError {
    /// The program could not be started, or talking to it failed.
    Io(io::Error),
    /// The program ran, but it reported a failure. `code` is `None` if it was
    /// stopped from outside.
    Failed { code: Option<i32>, stderr: String },
}

/// With this, `?` turns an `io::Error` into a `RunError`.
impl From<io::Error> for RunError {
    fn from(err: io::Error) -> RunError {
        RunError::Io(err)
    }
}

/// Runs a program, sends it `input`, waits for its end, and returns what it
/// printed. Bytes that aren't valid text are replaced by `�`.
///
/// A program may end without reading all of its input. That is not an error.
pub fn run(program: &str, args: &[&str], input: &str) -> Result<String, RunError> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().expect("stdin is piped");

    // A scoped thread may borrow `input`.
    let (written, out) = thread::scope(|s| {
        // `move` gives `stdin` to the thread. It is dropped at the end of the
        // closure, and that tells the program that there is no more input.
        let writer = s.spawn(move || stdin.write_all(input.as_bytes()));
        // Reads stdout and stderr at the same time, then waits for the end.
        let out = child.wait_with_output();
        (writer.join().expect("the writer doesn't panic"), out)
    });
    let out = out?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        return Err(RunError::Failed { code: out.status.code(), stderr });
    }
    match written {
        // The program ended before it had read everything.
        Err(err) if err.kind() == ErrorKind::BrokenPipe => {}
        other => other?,
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
