// This file is finished. The tests start this program.

use std::io::{self, Read, Write};
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        // Prints every argument on a line of its own.
        Some("show") => args[1..].iter().for_each(|arg| println!("[{arg}]")),
        // Prints its input in capital letters, piece by piece.
        Some("shout") => {
            let (mut stdin, mut stdout) = (io::stdin(), io::stdout());
            let mut buf = [0; 4096];
            while let Ok(n @ 1..) = stdin.read(&mut buf) {
                buf[..n].make_ascii_uppercase();
                stdout.write_all(&buf[..n]).unwrap();
            }
        }
        // Fails without looking at its input.
        Some("fail") => {
            print!("half a result");
            eprintln!("no such table");
            exit(3)
        }
        // Succeeds without looking at its input.
        Some("ignore") => println!("done"),
        _ => exit(99),
    }
}
