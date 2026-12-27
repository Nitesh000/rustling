use build_scripts::{MESSAGES, message};

#[test]
fn simple_messages_arrive() {
    assert_eq!(message("E001"), Some("Can't read the file"));
    assert_eq!(message("E999"), None);
}

#[test]
fn special_characters_survive() {
    assert_eq!(message("E002"), Some("Unknown key. Did you mean \"timeout\"?"), "quotes");
    assert_eq!(message("E100"), Some("The path C:\\temp is not writable"), "backslashes");
    assert_eq!(message("E101"), Some("{} is not a number"), "braces");
}

#[test]
fn only_the_first_equals_sign_separates() {
    assert_eq!(message("E003"), Some("A line must look like key = value"));
}

#[test]
fn comments_and_empty_lines_are_skipped() {
    let codes: Vec<&str> = MESSAGES.iter().map(|(code, _)| *code).collect();
    assert_eq!(codes, ["E001", "E002", "E003", "E100", "E101"]);
}

#[test]
fn cargo_knows_when_to_run_the_script_again() {
    let script = include_str!("build.rs");
    let code: String = script
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        code.contains("cargo::rerun-if-changed=messages.txt")
            || code.contains("cargo:rerun-if-changed=messages.txt"),
        "tell Cargo to watch messages.txt. Otherwise it runs the script again when any file changes",
    );
}
