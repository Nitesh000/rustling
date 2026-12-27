use ci_pipeline::{Value, commands, jobs, parse};

fn ci() -> Value {
    parse(include_str!("ci.yml"))
}

/// All commands with this text in them, one per line or `&&`.
fn all(part: &str) -> Vec<String> {
    let text: Vec<String> = jobs(&ci()).iter().map(|(_, job)| commands(job)).collect();
    let text = text.join("\n").replace("&&", "\n");
    text.lines().filter(|l| l.contains(part)).map(|l| l.trim().to_string()).collect()
}

#[test]
fn it_runs_before_the_merge() {
    let on = &ci()["on"];
    let has = |event: &str| {
        on.as_str() == Some(event)
            || on.as_sequence().is_some_and(|s| s.iter().any(|e| e.as_str() == Some(event)))
            || on.as_mapping().is_some_and(|m| m.contains_key(event))
    };
    assert!(has("pull_request"), "run on pull_request, or errors are found after the merge");
    assert!(
        !has("pull_request_target"),
        "pull_request_target gives strangers' code access to your secrets"
    );
    assert!(has("push"), "run on push too: two good changes can be bad together");
    let branches = &on["push"]["branches"];
    let main = branches.as_sequence().is_some_and(|b| b.iter().any(|b| b.as_str() == Some("main")));
    assert!(main, "push only for `main`: a pull request would start everything twice");
}

#[test]
fn the_format_is_checked() {
    let fmt = all("cargo fmt");
    assert!(
        fmt.iter().any(|c| c.contains("--check")),
        "without --check, fmt repairs the copy on the server and is happy: {fmt:?}"
    );
}

#[test]
fn clippy_warnings_are_errors() {
    let clippy = all("cargo clippy");
    assert!(
        clippy.iter().any(|c| c.contains("--all-targets")),
        "tests and examples have code too: {clippy:?}"
    );
    assert!(
        clippy.iter().any(|c| c.contains("-- -D warnings")),
        "a warning in a log is read by nobody: {clippy:?}"
    );
}

#[test]
fn the_tests_run_on_all_systems() {
    let jobs = jobs(&ci());
    let (_, job) = jobs
        .iter()
        .find(|(_, j)| commands(j).contains("cargo test"))
        .expect("a job with `cargo test`");
    let matrix = &job["strategy"]["matrix"];
    let (key, systems) = matrix
        .as_mapping()
        .and_then(|m| {
            m.iter().find(|(_, v)| {
                v.as_sequence().is_some_and(|s| {
                    s.iter().any(|x| x.as_str().is_some_and(|x| x.starts_with("ubuntu")))
                })
            })
        })
        .expect("strategy.matrix with a list of systems");
    for system in ["ubuntu", "windows", "macos"] {
        let found = systems
            .as_sequence()
            .unwrap()
            .iter()
            .any(|s| s.as_str().is_some_and(|s| s.starts_with(system)));
        assert!(found, "{system} is missing in the matrix");
    }
    let runs_on: String = job["runs-on"].as_str().unwrap_or_default().split_whitespace().collect();
    let wanted = format!("${{{{matrix.{}}}}}", key.as_str().unwrap());
    assert_eq!(runs_on, wanted, "a matrix does nothing until `runs-on` uses it");
    assert_eq!(
        job["strategy"]["fail-fast"],
        Value::Bool(false),
        "see all systems that fail, not only the first"
    );
}

#[test]
fn the_lock_file_is_respected() {
    for command in all("cargo test").iter().chain(&all("cargo clippy")) {
        let before_dashes = command.split(" -- ").next().unwrap();
        assert!(before_dashes.contains("--locked"), "`{command}` would quietly take new versions");
    }
}

#[test]
fn the_token_can_only_read() {
    let permissions = &ci()["permissions"];
    assert_eq!(permissions["contents"].as_str(), Some("read"), "at the top level, for all jobs");
    let writes =
        permissions.as_mapping().into_iter().flatten().any(|(_, v)| v.as_str() == Some("write"));
    assert!(!writes, "checking code needs no write access");
}

#[test]
fn every_job_can_run_and_ends() {
    for (name, job) in jobs(&ci()) {
        let minutes = job["timeout-minutes"].as_u64();
        assert!(
            minutes.is_some_and(|m| (1..=60).contains(&m)),
            "job {name}: a test that hangs costs 6 hours"
        );
        let steps = job["steps"].as_sequence().cloned().unwrap_or_default();
        let checkout = steps
            .iter()
            .position(|s| s["uses"].as_str().is_some_and(|u| u.starts_with("actions/checkout@")));
        let cargo =
            steps.iter().position(|s| s["run"].as_str().is_some_and(|r| r.contains("cargo ")));
        assert!(
            checkout.is_some() && (cargo.is_none() || checkout < cargo),
            "job {name}: every job starts on an empty machine and needs a checkout"
        );
    }
}

#[test]
fn nothing_fails_in_silence() {
    for (name, job) in jobs(&ci()) {
        assert!(
            !commands(&job).contains("|| true"),
            "job {name}: `|| true` makes every failure a success"
        );
        for part in job["steps"].as_sequence().into_iter().flatten().chain([&job]) {
            assert!(
                part["continue-on-error"].is_null()
                    || part["continue-on-error"] == Value::Bool(false),
                "job {name}: with continue-on-error the check is always green"
            );
        }
    }
}
