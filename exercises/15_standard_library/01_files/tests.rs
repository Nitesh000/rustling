use std::fs;

use files::{append_line, read_or, save};

#[test]
fn reads_a_file_that_exists() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    fs::write(&path, "volume = 7").unwrap();
    assert_eq!(read_or(&path, "volume = 5").unwrap(), "volume = 7");
}

#[test]
fn a_missing_file_gives_the_default() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    assert_eq!(read_or(&path, "volume = 5").unwrap(), "volume = 5");
    assert!(!path.exists(), "reading should not create the file");
}

#[test]
fn other_errors_are_not_hidden() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("photo.jpg");
    fs::write(&path, [0xFF, 0xD8, 0xFF]).unwrap();
    assert!(
        read_or(&path, "volume = 5").is_err(),
        "this file exists but is not text. With the default, the user would never learn about it",
    );
}

#[test]
fn append_keeps_what_was_there() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.log");
    append_line(&path, "started").unwrap();
    append_line(&path, "stopped").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "started\nstopped\n");
}

#[test]
fn save_replaces_the_whole_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    save(&path, "a long first version").unwrap();
    save(&path, "short").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "short");
    let files = fs::read_dir(dir.path()).unwrap().count();
    assert_eq!(files, 1, "the temporary file should be gone");
}

#[test]
fn a_failed_save_keeps_the_old_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    fs::write(&path, "old").unwrap();
    // A folder with the name of the temporary file: nobody can write to it.
    fs::create_dir(dir.path().join("settings.toml.tmp")).unwrap();
    assert!(save(&path, "new").is_err(), "the temporary file can't be written, so `save` fails");
    assert_eq!(fs::read_to_string(&path).unwrap(), "old");
}
