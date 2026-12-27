// build_scripts: Code that writes code
//
// If a package has a build.rs, Cargo compiles and runs it before the package.
// It can turn a data file into Rust code, so that the finished program doesn't
// have to read or parse anything:
//
//     let out = std::env::var("OUT_DIR").unwrap();      // a folder made for you
//     std::fs::write(Path::new(&out).join("x.rs"), code).unwrap();
//
// The crate then pulls the result in (see build_scripts.rs):
//
//     include!(concat!(env!("OUT_DIR"), "/x.rs"));
//
// Always write to OUT_DIR, never into your source folder. A script talks to
// Cargo by printing. This line says when Cargo has to run it again:
//
//     println!("cargo::rerun-if-changed=data.csv");
//
// YOUR TASK: messages.txt holds the error messages of a program, one per line:
//
//     E001 = Can't read the file
//
// Finish `generate`, and make sure that Cargo runs this script again after
// messages.txt changed, but not after every change to some other file.
//
// Check it:  cargo run -- check build_scripts
// Stuck?     cargo run -- hint build_scripts

use std::path::Path;
use std::{env, fs};

fn main() {
    let text = fs::read_to_string("messages.txt").expect("messages.txt is readable");
    let out = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    fs::write(Path::new(&out).join("messages.rs"), generate(&text)).expect("OUT_DIR is writable");
}

/// Returns Rust code for a table of all messages, in the order of the file:
///
///     pub const MESSAGES: &[(&str, &str)] = &[("E001", "Can't read the file"), ];
///
/// Empty lines and lines that start with `#` are skipped, and spaces around
/// the code and the message are dropped. Everything after the first `=` belongs
/// to the message.
fn generate(text: &str) -> String {
    let mut code = String::from("pub const MESSAGES: &[(&str, &str)] = &[\n");
    // TODO: one pair for every line of `text`
    let _ = text;
    code.push_str("];\n");
    code
}
