// files: Files, and what can go wrong with them (one possible solution)

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

/// Reads a file. If it doesn't exist, returns `default`. All other errors are
/// passed on.
pub fn read_or(path: &Path, default: &str) -> io::Result<String> {
    // Asking `path.exists()` first is worse: the file can appear or disappear
    // between the question and the reading.
    match fs::read_to_string(path) {
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(default.to_string()),
        other => other,
    }
}

/// Adds a line at the end of a file, and creates the file if necessary.
pub fn append_line(path: &Path, line: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;
    // One call with the whole line. `writeln!` may write in several pieces, and
    // another program that appends to the same log could get in between.
    file.write_all(format!("{line}\n").as_bytes())
}

/// Replaces a file safely: writes to `<path>.tmp` first and then renames it.
/// If anything fails, the old file is still there, unchanged.
pub fn save(path: &Path, text: &str) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp"); // settings.toml becomes settings.toml.tmp
    let mut file = fs::File::create(&temporary)?;
    file.write_all(text.as_bytes())?;
    // Waits until the disk has the data. Otherwise a power cut right after the
    // rename could leave an empty file.
    file.sync_all()?;
    drop(file); // some systems can't rename an open file
    fs::rename(&temporary, path)
}
