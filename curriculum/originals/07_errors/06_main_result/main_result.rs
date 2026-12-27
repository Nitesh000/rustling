// main_result: The last stop for errors
//
// Errors travel up with `?` until they reach `main`. What happens there is
// what the user sees.
//
// `fn main() -> Result<(), Box<dyn Error>>` is allowed and short. But for an
// error it prints the `Debug` form, for example
//
//     Error: ParseIntError { kind: InvalidDigit }
//
// That is a message for programmers. Real tools do it like this:
//
// - The result goes to stdout (`println!`), errors go to stderr (`eprintln!`).
//   So `tool > file.txt` puts no error message into the file.
// - The exit code tells other programs what happened: 0 is success, and
//   everything else is an error. Many tools use 2 for a wrong call.
//
// This program adds up its arguments. You can try it, for example with
// `cargo run -p main_result -- 1 2 3` in the folder `exercises`.
//
// YOUR TASK: write `main`.
//
// - Numbers: print the sum to stdout, exit code 0.
// - No arguments: print "usage: main_result NUMBER..." to stderr, code 2.
// - An error from `sum`: print "error: " and the message to stderr, code 1.
//
// Check it:  cargo run -- check main_result
// Stuck?     cargo run -- hint main_result

use std::error::Error;
use std::process::ExitCode;

/// Adds up numbers that arrive as text.
fn sum(args: &[String]) -> Result<i64, Box<dyn Error>> {
    let mut total: i64 = 0;
    for arg in args {
        let number: i64 = arg.parse().map_err(|e| format!("{arg:?} is not a number: {e}"))?;
        total = total.checked_add(number).ok_or("the sum is too large")?;
    }
    Ok(total)
}

fn main() -> ExitCode {
    // The first argument is the name of the program.
    let args: Vec<String> = std::env::args().skip(1).collect();
    // TODO: usage, errors and exit codes. `ExitCode::from(2)` makes a code.
    println!("{:?}", sum(&args));
    ExitCode::SUCCESS
}
