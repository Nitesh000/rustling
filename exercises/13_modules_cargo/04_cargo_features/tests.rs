use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/logline");

/// Runs Cargo on a copy of the project, so that your folder stays clean.
fn cargo(args: &[&str]) -> Result<String, String> {
    let dir = tempfile::tempdir().unwrap();
    copy(Path::new(PROJECT), dir.path());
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

/// What Cargo knows about the package `logline`.
fn package() -> Value {
    let text = cargo(&["metadata", "--format-version=1", "--no-deps"])
        .unwrap_or_else(|err| panic!("logline/Cargo.toml has a problem:\n{err}"));
    let all: Value = serde_json::from_str(&text).unwrap();
    let packages = all["packages"].as_array().unwrap();
    packages.iter().find(|p| p["name"] == "logline").expect("package logline").clone()
}

fn works_with(flags: &[&str]) {
    let args = [&["test", "--quiet", "--tests", "-p", "logline"], flags].concat();
    if let Err(output) = cargo(&args) {
        panic!("`cargo test {}` fails in the folder logline:\n{output}", flags.join(" "));
    }
}

#[test]
fn color_is_the_only_default() {
    let features = &package()["features"];
    assert!(features["color"].is_array(), "there is no feature called `color`");
    assert!(features["json"].is_array(), "there is no feature called `json`");
    assert_eq!(features["default"], json!(["color"]), "the default features");
}

#[test]
fn the_json_crate_is_optional() {
    let package = package();
    let deps = package["dependencies"].as_array().unwrap();
    let dep = deps.iter().find(|d| d["name"] == "logline-json").expect("keep the dependency");
    assert_eq!(dep["optional"], true, "everybody still has to build `logline-json`");
    let features = package["features"].as_object().unwrap();
    assert!(
        !features.contains_key("logline-json"),
        "`logline-json` became a feature that users can see. Write `dep:logline-json` to prevent that",
    );
}

#[test]
fn works_with_the_defaults() {
    works_with(&[]);
}

#[test]
fn works_without_any_features() {
    works_with(&["--no-default-features"]);
}

#[test]
fn works_with_only_json() {
    works_with(&["--no-default-features", "--features=json"]);
}

#[test]
fn works_with_everything() {
    works_with(&["--all-features"]);
}
