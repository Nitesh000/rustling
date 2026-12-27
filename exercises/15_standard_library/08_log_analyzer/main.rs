// This file is finished. It reads the file from the command line, or its input.

use std::fs::File;
use std::io::{self, BufReader};
use std::process::ExitCode;

use log_analyzer::analyze;

fn main() -> ExitCode {
    let report = match std::env::args_os().nth(1) {
        Some(path) => File::open(path).and_then(|file| analyze(BufReader::new(file))),
        None => analyze(io::stdin().lock()),
    };
    match report {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("can't read the log: {err}");
            ExitCode::FAILURE
        }
    }
}
