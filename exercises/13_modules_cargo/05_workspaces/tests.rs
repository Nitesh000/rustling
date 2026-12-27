use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

const PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/shop");
const CRATES: [&str; 3] = ["api", "pricing", "report"];

/// Runs Cargo on a copy of the project, so that your folder stays clean.
fn cargo(args: &[&str]) -> Result<String, String> {
    let dir = tempfile::tempdir().unwrap();
    copy(Path::new(PROJECT), dir.path());
    add_new_crate(dir.path());
    let out = Command::new(env!("CARGO"))
        .args(args)
        .arg("--offline")
        .current_dir(dir.path())
        .env("CARGO_TARGET_DIR", dir.path().join("target"))
        .env("CARGO_TERM_COLOR", "never")
        .env("RUSTFLAGS", "-D warnings")
        .output()
        .expect("cargo starts");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() { Ok(stdout) } else { Err(format!("{stdout}\n{stderr}")) }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_name() == "target" {
            continue;
        } else if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Next year somebody adds a crate, and doesn't think of the list of members.
fn add_new_crate(root: &Path) {
    let dir = root.join("crates/loyalty");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("Cargo.toml"), "[package]\nname = \"loyalty\"\nedition = \"2024\"\n").unwrap();
    fs::write(dir.join("src/lib.rs"), "").unwrap();
}

fn metadata() -> Value {
    let text = cargo(&["metadata", "--format-version=1", "--no-deps"])
        .unwrap_or_else(|err| panic!("Cargo can't read the workspace:\n{err}"));
    serde_json::from_str(&text).unwrap()
}

/// Reads one of the Cargo.toml files. "" is the one at the top.
fn manifest(name: &str) -> toml::Table {
    let dir = if name.is_empty() { PROJECT.into() } else { format!("{PROJECT}/crates/{name}") };
    let text = fs::read_to_string(format!("{dir}/Cargo.toml")).unwrap();
    text.parse().unwrap_or_else(|err| panic!("{dir}/Cargo.toml: {err}"))
}

fn inherits(value: Option<&toml::Value>) -> bool {
    value.and_then(|v| v.get("workspace")).and_then(toml::Value::as_bool) == Some(true)
}

#[test]
fn every_folder_in_crates_is_a_member() {
    let data = metadata();
    let names: Vec<&str> =
        data["packages"].as_array().unwrap().iter().filter_map(|p| p["name"].as_str()).collect();
    for name in CRATES {
        assert!(names.contains(&name), "{name} is not a member. The members are {names:?}");
    }
    assert!(
        names.contains(&"loyalty"),
        "somebody added the folder crates/loyalty, and it isn't a member. A pattern would find it",
    );
}

#[test]
fn version_and_edition_come_from_the_workspace() {
    let data = metadata();
    for package in data["packages"].as_array().unwrap() {
        let name = package["name"].as_str().unwrap();
        if CRATES.contains(&name) {
            assert_eq!(package["version"], "1.4.0", "version of {name}");
            assert_eq!(package["edition"], "2024", "edition of {name}");
        }
    }
    for name in CRATES {
        let package = &manifest(name)["package"];
        assert!(inherits(package.get("version")), "{name} should inherit its version");
        assert!(inherits(package.get("edition")), "{name} should inherit its edition");
    }
}

#[test]
fn pricing_is_listed_once() {
    let root = manifest("");
    let listed = root["workspace"].get("dependencies").and_then(|d| d.get("pricing"));
    assert!(listed.is_some(), "the file at the top has no workspace dependency `pricing`");
    for name in ["api", "report"] {
        let deps = manifest(name);
        let dep = deps.get("dependencies").and_then(|d| d.get("pricing"));
        assert!(inherits(dep), "{name} should inherit the dependency `pricing`");
    }
}

#[test]
fn the_lint_applies_to_every_crate() {
    let root = manifest("");
    let level = root["workspace"].get("lints").and_then(|l| l.get("rust")?.get("unsafe_code"));
    assert_eq!(level.and_then(toml::Value::as_str), Some("forbid"), "unsafe_code at the top");
    for name in CRATES {
        assert!(
            inherits(manifest(name).get("lints")),
            "{name} doesn't ask for the lints of the workspace, so they don't apply to it",
        );
    }
}

#[test]
fn all_tests_run_with_one_command() {
    let output = cargo(&["test", "--workspace", "--lib"]).unwrap_or_else(|err| panic!("{err}"));
    assert!(output.contains("report_adds_up_the_sales ... ok"), "`report` was not tested:\n{output}");
}
