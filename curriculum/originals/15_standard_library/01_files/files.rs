// files: Files, and what can go wrong with them
//
//     fs::read_to_string(path)?        // the whole file as text
//     fs::write(path, "text")?         // creates the file or REPLACES it
//     OpenOptions::new().append(true)  // choose exactly how to open
//
// Every call can fail, and the reason matters. A settings file that doesn't
// exist yet is normal. One that you may not read is a problem that the user has
// to hear about. `err.kind()` tells them apart: `ErrorKind::NotFound`,
// `ErrorKind::PermissionDenied`, ...
//
// `fs::write` empties the file first. If the program is stopped at that moment,
// or the disk is full, old AND new content are lost. So careful programs write
// a second file next to the first one, and then rename it. On one disk a rename
// happens completely or not at all.
//
// YOUR TASK: write the three functions.
//
// Check it:  cargo run -- check files
// Stuck?     cargo run -- hint files

use std::io;
use std::path::Path;

/// Reads a file. If it doesn't exist, returns `default`. All other errors are
/// passed on.
pub fn read_or(path: &Path, default: &str) -> io::Result<String> {
    todo!("read {} or return {default:?}", path.display())
}

/// Adds a line at the end of a file, and creates the file if necessary.
pub fn append_line(path: &Path, line: &str) -> io::Result<()> {
    todo!("append {line:?} to {}", path.display())
}

/// Replaces a file safely: writes to `<path>.tmp` first and then renames it.
/// If anything fails, the old file is still there, unchanged.
pub fn save(path: &Path, text: &str) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp"); // settings.toml becomes settings.toml.tmp
    todo!("write {} bytes to {temporary:?} and rename it", text.len())
}
