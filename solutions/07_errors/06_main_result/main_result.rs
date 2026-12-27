// main_result: The last stop for errors (one possible solution)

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

// Returning an ExitCode is better than calling `std::process::exit`, which
// stops at once and skips the cleanup of all values that are still alive.
fn main() -> ExitCode {
    // The first argument is the name of the program.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: main_result NUMBER...");
        return ExitCode::from(2);
    }
    match sum(&args) {
        Ok(total) => {
            println!("{total}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            // `{e}` is the message for people, `{e:?}` the one for programmers.
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
