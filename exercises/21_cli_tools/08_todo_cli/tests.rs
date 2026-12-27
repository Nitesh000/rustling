use std::fs;
use std::path::PathBuf;

use assert_cmd::assert::Assert;
use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;
use serde_json::{Value, json};
use tempfile::TempDir;

struct Todo {
    dir: TempDir,
}

impl Todo {
    fn new() -> Self {
        Todo { dir: tempfile::tempdir().unwrap() }
    }

    fn file(&self) -> PathBuf {
        self.dir.path().join("my.json")
    }

    /// Runs `todo_cli --file <our file> <args>`.
    fn run(&self, args: &[&str]) -> Assert {
        cargo_bin_cmd!("todo_cli")
            .current_dir(self.dir.path())
            .env_remove("TODO_FILE")
            .arg("--file")
            .arg(self.file())
            .args(args)
            .assert()
    }

    fn json(&self, args: &[&str]) -> Value {
        let out = self.run(args).success().get_output().stdout.clone();
        serde_json::from_slice(&out).expect("the output must be JSON, and nothing else")
    }
}

#[test]
fn the_example_from_the_task() {
    let todo = Todo::new();
    todo.run(&["add", "buy", "milk"]).success().stdout("added 1: buy milk\n");
    todo.run(&["add", "call Ada"]).success().stdout("added 2: call Ada\n");
    todo.run(&["done", "1"]).success().stdout("done 1: buy milk\n");
    todo.run(&["list"]).success().stdout("2 [ ] call Ada\n");
    todo.run(&["list", "--all"]).success().stdout("1 [x] buy milk\n2 [ ] call Ada\n");
    todo.run(&["remove", "2"]).success().stdout("removed 2: call Ada\n");
    todo.run(&["list"]).success().stdout("");
}

#[test]
fn no_file_is_an_empty_list() {
    let todo = Todo::new();
    todo.run(&["list"]).success().stdout("").stderr("");
    assert_eq!(todo.json(&["list", "--json"]), json!([]));
}

#[test]
fn json_for_other_programs() {
    let todo = Todo::new();
    todo.run(&["add", "a \"quoted\" ü"]).success();
    todo.run(&["add", "second"]).success();
    todo.run(&["done", "2"]).success();
    let first = json!({"id": 1, "text": "a \"quoted\" ü", "done": false});
    let second = json!({"id": 2, "text": "second", "done": true});
    assert_eq!(todo.json(&["list", "--json"]), json!([first]), "only the open items, as in the normal list");
    assert_eq!(todo.json(&["list", "--all", "--json"]), json!([first, second]));
}

#[test]
fn ids_are_never_used_again() {
    let todo = Todo::new();
    todo.run(&["add", "one"]).success();
    todo.run(&["add", "two"]).success();
    todo.run(&["remove", "2"]).success();
    todo.run(&["add", "three"]).success().stdout("added 3: three\n");
    for id in ["1", "3"] {
        todo.run(&["remove", id]).success();
    }
    todo.run(&["add", "four"]).success().stdout("added 4: four\n");
}

#[test]
fn an_unknown_id_is_an_error() {
    let todo = Todo::new();
    todo.run(&["add", "one"]).success();
    let before = fs::read(todo.file()).unwrap();
    todo.run(&["done", "9"]).code(1).stdout("").stderr(contains("9"));
    todo.run(&["remove", "9"]).code(1).stdout("").stderr(contains("9"));
    assert_eq!(fs::read(todo.file()).unwrap(), before, "a failed command must not change the file");
}

#[test]
fn an_empty_item_is_a_mistake() {
    Todo::new().run(&["add"]).code(2).stdout(""); // clap uses 2 for wrong arguments
}

#[test]
fn a_broken_file_is_reported_and_kept() {
    let todo = Todo::new();
    let broken = "[{\"id\": 1, \"text\": \"important";
    fs::write(todo.file(), broken).unwrap();
    todo.run(&["add", "x"]).code(1).stdout("").stderr(contains("my.json"));
    todo.run(&["list"]).code(1).stdout("").stderr(contains("my.json"));
    assert_eq!(fs::read_to_string(todo.file()).unwrap(), broken, "the owner could still have repaired it");
}

#[test]
fn a_file_that_cannot_be_read_is_not_an_empty_list() {
    let todo = Todo::new();
    fs::create_dir(todo.file()).unwrap(); // a folder where the file should be
    todo.run(&["list"]).code(1).stderr(contains("my.json"));
}

#[test]
fn saving_leaves_nothing_behind() {
    let todo = Todo::new();
    todo.run(&["add", "one"]).success();
    todo.run(&["add", "two"]).success();
    let names: Vec<_> = fs::read_dir(todo.dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, ["my.json"], "temporary files must disappear");
}

#[test]
fn the_file_can_come_from_the_environment() {
    let todo = Todo::new();
    let run = || {
        let mut cmd = cargo_bin_cmd!("todo_cli");
        cmd.current_dir(todo.dir.path()).env_remove("TODO_FILE");
        cmd
    };
    run().env("TODO_FILE", "env.json").args(["add", "one"]).assert().success();
    assert!(todo.dir.path().join("env.json").is_file(), "TODO_FILE=env.json");
    run().args(["add", "one"]).assert().success();
    assert!(todo.dir.path().join("todo.json").is_file(), "the default is todo.json in the current folder");
}
