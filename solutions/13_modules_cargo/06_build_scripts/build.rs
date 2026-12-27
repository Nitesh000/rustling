// build_scripts: Code that writes code (one possible solution)

use std::path::Path;
use std::{env, fs};

fn main() {
    // Without this line Cargo watches every file of the package, and builds the
    // crate again after each change to a README.
    println!("cargo::rerun-if-changed=messages.txt");

    let text = fs::read_to_string("messages.txt").expect("messages.txt is readable");
    let out = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    fs::write(Path::new(&out).join("messages.rs"), generate(&text)).expect("OUT_DIR is writable");
}

/// Returns Rust code for a table of all messages, in the order of the file.
fn generate(text: &str) -> String {
    let mut code = String::from("pub const MESSAGES: &[(&str, &str)] = &[\n");
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // A bad line stops the build. That is better than a missing message.
        let (key, message) = line.split_once('=').expect("every line looks like CODE = message");
        // `{:?}` adds the quotes and escapes `"` and `\` the way Rust needs it.
        code.push_str(&format!("    ({:?}, {:?}),\n", key.trim(), message.trim()));
    }
    code.push_str("];\n");
    code
}
