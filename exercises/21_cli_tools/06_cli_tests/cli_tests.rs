// This program is correct. Write your tests in tests.rs.
//
//     cli_tests <COLUMN> [FILE]
//
// Adds up one column of a CSV file, or of stdin if there is no file. Prints the
// sum and nothing else. Empty cells count as 0.
//
// Errors go to stderr, and stdout stays empty. The exit code is
//     0  if all is well
//     1  if the input is bad. The message names the line, as an editor counts
//     2  if the arguments are wrong. The message shows how to use the program

use std::io::Read;
use std::process::ExitCode;

fn sum(text: &str, column: &str) -> Result<i64, String> {
    let mut lines = text.lines().enumerate();
    let (_, header) = lines.next().ok_or("the input is empty")?;
    let index = header.split(',').position(|c| c == column).ok_or(format!("no column {column}"))?;
    let mut sum = 0;
    for (i, line) in lines {
        let cell = line.split(',').nth(index).unwrap_or("").trim();
        if cell.is_empty() {
            continue;
        }
        sum += cell.parse::<i64>().map_err(|_| format!("line {}: {cell} isn't a number", i + 1))?;
    }
    Ok(sum)
}

fn read(file: Option<&String>) -> Result<String, String> {
    if let Some(path) = file {
        return std::fs::read_to_string(path).map_err(|e| format!("can't read {path}: {e}"));
    }
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|e| format!("can't read stdin: {e}"))?;
    Ok(text)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.len() > 2 {
        eprintln!("usage: cli_tests <COLUMN> [FILE]");
        return ExitCode::from(2);
    }
    match read(args.get(1)).and_then(|text| sum(&text, &args[0])) {
        Ok(sum) => {
            println!("{sum}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}
