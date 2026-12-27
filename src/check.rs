//! Builds an exercise with Cargo, runs its check, and turns the result into data.

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::course::{Course, Exercise, Mode};

/// One message from the compiler or Clippy.
#[derive(Clone, Debug, Default)]
pub struct Diagnostic {
    pub error: bool,
    /// `E0382`, `clippy::needless_range_loop`, ... or empty.
    pub code: String,
    pub message: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    /// What rustc prints, without and with colours.
    pub rendered: String,
    pub ansi: String,
}

/// One test that failed.
#[derive(Clone, Debug, Default)]
pub struct Failure {
    pub name: String,
    pub output: String,
}

/// The result of one planted bug.
#[derive(Clone, Debug)]
pub struct Mutant {
    /// The first comment line of the mutant.
    pub description: String,
    pub caught: bool,
}

#[derive(Clone, Debug)]
pub enum Outcome {
    Passed,
    /// It doesn't compile. Errors come first.
    Build(Vec<Diagnostic>),
    /// The program printed something else.
    Output {
        want: String,
        got: String,
    },
    /// The program or a test binary crashed.
    Crash {
        status: String,
        stdout: String,
        stderr: String,
    },
    Tests {
        passed: usize,
        failed: Vec<Failure>,
    },
    /// The learner's tests pass on the real code but miss planted bugs.
    Mutants(Vec<Mutant>),
    /// The learner's tests fail on correct code.
    TestsRejectCorrectCode(Vec<Failure>),
    Clippy(Vec<Diagnostic>),
    TimedOut(Duration),
    /// Cargo itself failed: a broken manifest, no network for a download, ...
    Cargo(String),
    Cancelled,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub outcome: Outcome,
    /// Warnings that don't stop the exercise from passing.
    pub warnings: Vec<Diagnostic>,
    /// What a passing program or test printed, worth showing after success.
    pub stdout: String,
    pub tests_passed: usize,
    pub took: Duration,
    /// Everything the tools printed.
    pub raw: String,
}

impl Report {
    pub fn passed(&self) -> bool {
        matches!(self.outcome, Outcome::Passed)
    }
}

/// The last line that Cargo printed, to show while it works.
pub type Live = Arc<Mutex<String>>;

/// How long an exercise may run (not counting compilation).
const TIME_LIMIT: Duration = Duration::from_secs(30);

pub struct Checker {
    /// The workspace that contains the packages, normally `exercises`.
    workspace: PathBuf,
    target: PathBuf,
    mutants: PathBuf,
    scratch: PathBuf,
    cancel: Arc<AtomicBool>,
    live: Live,
    raw: String,
}

/// The shared build folder. `RUSTLING_TARGET` moves it.
pub fn target_dir(root: &Path) -> PathBuf {
    std::env::var_os("RUSTLING_TARGET").map_or_else(|| root.join(".rustling/target"), PathBuf::from)
}

impl Checker {
    pub fn new(course: &Course) -> Checker {
        Checker::in_workspace(course, course.root.join("exercises"))
    }

    pub fn in_workspace(course: &Course, workspace: PathBuf) -> Checker {
        let target = target_dir(&course.root);
        Checker {
            workspace,
            mutants: course.root.join("curriculum/mutants"),
            scratch: target.with_file_name("mutants"),
            target,
            cancel: Arc::default(),
            live: Live::default(),
            raw: String::new(),
        }
    }

    /// Setting this flag stops the check as soon as possible.
    pub fn cancel_flag(mut self, flag: Arc<AtomicBool>) -> Checker {
        self.cancel = flag;
        self
    }

    /// Cargo's progress goes here.
    pub fn live(mut self, live: Live) -> Checker {
        self.live = live;
        self
    }

    pub fn check(mut self, e: &Exercise) -> Report {
        let start = Instant::now();
        let mut report = Report {
            outcome: Outcome::Passed,
            warnings: vec![],
            stdout: String::new(),
            tests_passed: 0,
            took: Duration::ZERO,
            raw: String::new(),
        };
        report.outcome = match self.run(e, &mut report) {
            Ok(outcome) => outcome,
            Err(err) => Outcome::Cargo(format!("{err:#}")),
        };
        if self.cancel.load(Ordering::Relaxed) {
            report.outcome = Outcome::Cancelled;
        }
        report.took = start.elapsed();
        report.raw = self.raw;
        report
    }

    fn run(&mut self, e: &Exercise, report: &mut Report) -> Result<Outcome> {
        let ws = self.workspace.clone();
        let outcome = match e.mode {
            Mode::Run => self.run_program(&ws, e, report)?,
            Mode::Test => self.run_tests(&ws, e, report)?,
            Mode::Mutate => self.run_mutants(e, report)?,
        };
        if !matches!(outcome, Outcome::Passed) {
            return Ok(outcome);
        }
        if e.doctest {
            let doc = self.run_doctests(&ws, e, report)?;
            if !matches!(doc, Outcome::Passed) {
                return Ok(doc);
            }
        }
        if e.clippy {
            let built =
                self.cargo(&ws, e, &["clippy", "--all-targets"], &["--", "-D", "warnings"])?;
            let mine: Vec<_> = built.diagnostics;
            if !built.ok {
                return Ok(if mine.is_empty() {
                    Outcome::Cargo(built.stderr)
                } else {
                    Outcome::Clippy(mine)
                });
            }
        }
        Ok(Outcome::Passed)
    }

    fn run_program(&mut self, ws: &Path, e: &Exercise, report: &mut Report) -> Result<Outcome> {
        let built = self.cargo(ws, e, &["build"], &[])?;
        if let Some(bad) = built.problem(report) {
            return Ok(bad);
        }
        let Some(exe) = built.executables.first() else { bail!("{} has no program to run", e.id) };
        let out = self.execute(Command::new(exe).args(&e.args), &pkg_dir(ws, e), &e.stdin)?;
        let Some(out) = out else { return Ok(Outcome::TimedOut(TIME_LIMIT)) };
        self.log(&out.stdout);
        self.log(&out.stderr);
        if !out.ok {
            return Ok(Outcome::Crash {
                status: out.status,
                stdout: out.stdout,
                stderr: out.stderr,
            });
        }
        if tidy(&out.stdout) != tidy(&e.expect) {
            return Ok(Outcome::Output { want: tidy(&e.expect), got: tidy(&out.stdout) });
        }
        report.stdout = out.stdout;
        Ok(Outcome::Passed)
    }

    fn run_tests(&mut self, ws: &Path, e: &Exercise, report: &mut Report) -> Result<Outcome> {
        let built = self.cargo(ws, e, &["test", "--no-run", "--tests"], &[])?;
        if let Some(bad) = built.problem(report) {
            return Ok(bad);
        }
        let mut failed = vec![];
        for exe in &built.executables {
            let out = self.execute(&mut Command::new(exe), &pkg_dir(ws, e), "")?;
            let Some(out) = out else { return Ok(Outcome::TimedOut(TIME_LIMIT)) };
            self.log(&out.stdout);
            self.log(&out.stderr);
            let (passed, bad) = parse_tests(&out.stdout);
            report.tests_passed += passed;
            if !out.ok && bad.is_empty() {
                return Ok(Outcome::Crash {
                    status: out.status,
                    stdout: out.stdout,
                    stderr: out.stderr,
                });
            }
            failed.extend(bad);
        }
        if !failed.is_empty() {
            return Ok(Outcome::Tests { passed: report.tests_passed, failed });
        }
        if report.tests_passed == 0 && !e.doctest {
            return Ok(Outcome::Tests {
                passed: 0,
                failed: vec![Failure {
                    name: "no tests".into(),
                    output: "No test ran. Did a #[test] get lost?".into(),
                }],
            });
        }
        Ok(Outcome::Passed)
    }

    fn run_doctests(&mut self, ws: &Path, e: &Exercise, report: &mut Report) -> Result<Outcome> {
        let mut cmd = self.command(ws, e, &["test", "--doc"]);
        let Some(out) = run_limited(
            &mut cmd,
            "",
            Duration::from_secs(300),
            &self.cancel,
            Some(self.live.clone()),
        )?
        else {
            return Ok(Outcome::TimedOut(TIME_LIMIT));
        };
        self.log(&out.stdout);
        self.log(&out.stderr);
        let (passed, failed) = parse_tests(&out.stdout);
        report.tests_passed += passed;
        if !failed.is_empty() {
            return Ok(Outcome::Tests { passed: report.tests_passed, failed });
        }
        if !out.ok {
            return Ok(Outcome::Cargo(out.stderr));
        }
        if passed == 0 {
            return Ok(Outcome::Tests {
                passed: report.tests_passed,
                failed: vec![Failure {
                    name: "no doc examples".into(),
                    output: "This exercise needs at least one example in a /// comment.".into(),
                }],
            });
        }
        Ok(Outcome::Passed)
    }

    fn run_mutants(&mut self, e: &Exercise, report: &mut Report) -> Result<Outcome> {
        let ws = self.workspace.clone();
        match self.run_tests(&ws, e, report)? {
            Outcome::Passed => {}
            Outcome::Tests { failed, .. } if failed[0].name != "no tests" => {
                return Ok(Outcome::TestsRejectCorrectCode(failed));
            }
            other => return Ok(other),
        }
        let mut results = vec![];
        let scratch = self.scratch.join(&e.id);
        for file in mutant_files(&self.mutants.join(&e.id))? {
            let code = std::fs::read_to_string(&file)?;
            overlay(&self.workspace, &scratch, &[e])?;
            std::fs::write(pkg_dir(&scratch, e).join(&e.target), &code)?;
            let mut quiet = report.clone();
            let caught = match self.run_tests(&scratch, e, &mut quiet)? {
                Outcome::Passed => false,
                Outcome::Build(d) => {
                    let first = d.first().map(|d| d.rendered.clone()).unwrap_or_default();
                    bail!("your tests don't compile against {}:\n{first}", file.display())
                }
                Outcome::Cargo(err) => bail!(err),
                _ => true, // failed, crashed or hung
            };
            if self.cancel.load(Ordering::Relaxed) {
                return Ok(Outcome::Cancelled);
            }
            let description = code
                .lines()
                .next()
                .unwrap_or_default()
                .trim_start_matches(['/', '!', ' '])
                .to_string();
            results.push(Mutant { description, caught });
        }
        if results.is_empty() {
            bail!("{} has no planted bugs", e.id);
        }
        Ok(if results.iter().all(|m| m.caught) {
            Outcome::Passed
        } else {
            Outcome::Mutants(results)
        })
    }

    fn command(&self, ws: &Path, e: &Exercise, args: &[&str]) -> Command {
        let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
        cmd.args(args)
            .args(["-p", &e.id])
            .current_dir(ws)
            .env("CARGO_TARGET_DIR", &self.target)
            .env("CARGO_TERM_COLOR", "never");
        // `cargo run` sets variables for its own package that would confuse ours.
        for (key, _) in std::env::vars_os() {
            let k = key.to_string_lossy();
            if k.starts_with("CARGO_PKG_")
                || k.starts_with("CARGO_MANIFEST_")
                || k == "CARGO_BIN_NAME"
            {
                cmd.env_remove(&key);
            }
        }
        if e.release {
            cmd.arg("--release");
        }
        cmd
    }

    fn cargo(&mut self, ws: &Path, e: &Exercise, args: &[&str], tail: &[&str]) -> Result<Built> {
        let mut cmd = self.command(ws, e, args);
        cmd.arg("--message-format=json-diagnostic-rendered-ansi").args(tail);
        let out = run_limited(
            &mut cmd,
            "",
            Duration::from_secs(1800),
            &self.cancel,
            Some(self.live.clone()),
        )?
        .context("Cargo took more than half an hour")?;
        let mut built = Built { ok: out.ok, stderr: out.stderr, ..Built::default() };
        for line in out.stdout.lines() {
            let Ok(msg) = serde_json::from_str::<Value>(line) else { continue };
            match msg["reason"].as_str() {
                Some("compiler-artifact") => {
                    if let Some(exe) = msg["executable"].as_str() {
                        // `cargo test` also builds the plain program, for CARGO_BIN_EXE_*.
                        if args[0] != "test" || msg["profile"]["test"] == true {
                            built.executables.push(exe.into());
                        }
                    }
                }
                Some("compiler-message") => {
                    if let Some(d) = diagnostic(&msg["message"])
                        && !built.diagnostics.iter().any(|o| o.rendered == d.rendered)
                    {
                        self.log(&d.rendered);
                        built.diagnostics.push(d);
                    }
                }
                _ => {}
            }
        }
        built.diagnostics.sort_by_key(|d| !d.error);
        let stderr = built.stderr.clone();
        self.log(&stderr);
        Ok(built)
    }

    fn execute(&self, cmd: &mut Command, dir: &Path, stdin: &str) -> Result<Option<Output>> {
        cmd.current_dir(dir).env("CARGO_MANIFEST_DIR", dir).env_remove("RUST_BACKTRACE");
        run_limited(cmd, stdin, TIME_LIMIT, &self.cancel, None)
    }

    fn log(&mut self, text: &str) {
        if !text.trim().is_empty() {
            self.raw.push_str(text.trim_end());
            self.raw.push('\n');
        }
    }
}

#[derive(Default)]
struct Built {
    ok: bool,
    diagnostics: Vec<Diagnostic>,
    executables: Vec<PathBuf>,
    stderr: String,
}

impl Built {
    /// Why the build failed, if it did. Keeps the warnings otherwise.
    fn problem(&self, report: &mut Report) -> Option<Outcome> {
        let (errors, warnings): (Vec<_>, Vec<_>) =
            self.diagnostics.iter().cloned().partition(|d| d.error);
        report.warnings = warnings;
        if self.ok {
            None
        } else if errors.is_empty() {
            Some(Outcome::Cargo(self.stderr.clone()))
        } else {
            Some(Outcome::Build(errors))
        }
    }
}

fn pkg_dir(ws: &Path, e: &Exercise) -> PathBuf {
    ws.join(&e.path)
}

/// Line endings and spaces at the end of a line never decide an exercise.
fn tidy(s: &str) -> String {
    let lines: Vec<&str> = s.trim_end().lines().map(str::trim_end).collect();
    lines.join("\n")
}

fn diagnostic(m: &Value) -> Option<Diagnostic> {
    let level = m["level"].as_str()?;
    if level != "error" && level != "warning" {
        return None;
    }
    let spans = m["spans"].as_array()?;
    let message = m["message"].as_str()?.to_string();
    // "aborting due to 2 previous errors", "3 warnings emitted"
    if spans.is_empty() && (message.starts_with("aborting due to") || message.ends_with("emitted"))
    {
        return None;
    }
    let span = spans.iter().find(|s| s["is_primary"] == true);
    let ansi = m["rendered"].as_str().unwrap_or_default().to_string();
    Some(Diagnostic {
        error: level == "error",
        code: m["code"]["code"].as_str().unwrap_or_default().to_string(),
        message,
        file: span.and_then(|s| s["file_name"].as_str()).unwrap_or_default().replace('\\', "/"),
        line: span.and_then(|s| s["line_start"].as_u64()).unwrap_or(0) as usize,
        column: span.and_then(|s| s["column_start"].as_u64()).unwrap_or(0) as usize,
        rendered: strip_ansi(&ansi),
        ansi,
    })
}

pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Reads what libtest prints: how many passed, and which failed with what output.
fn parse_tests(stdout: &str) -> (usize, Vec<Failure>) {
    let mut passed = 0;
    let mut names = BTreeSet::new();
    let mut outputs: Vec<Failure> = vec![];
    let mut current: Option<Failure> = None;
    for line in stdout.lines() {
        if let Some(name) = line.strip_prefix("---- ").and_then(|l| l.strip_suffix(" stdout ----"))
        {
            outputs.extend(current.take());
            current = Some(Failure { name: name.to_string(), output: String::new() });
        } else if line == "failures:" || line.starts_with("test result:") {
            outputs.extend(current.take());
        } else if let Some(f) = &mut current {
            if !line.starts_with("note: run with `RUST_BACKTRACE") {
                f.output.push_str(line);
                f.output.push('\n');
            }
        } else if let Some(rest) = line.strip_prefix("test ") {
            // Printing tests can put text before the verdict, so look at the end only.
            if rest.ends_with("... ok") {
                passed += 1;
            } else if let Some(name) = rest.strip_suffix(" ... FAILED") {
                names.insert(name.to_string());
            }
        }
    }
    outputs.extend(current);
    for f in &mut outputs {
        f.output = f.output.trim().to_string();
        names.remove(&f.name);
    }
    outputs.extend(names.into_iter().map(|name| Failure { name, output: String::new() }));
    (passed, outputs)
}

struct Output {
    ok: bool,
    status: String,
    stdout: String,
    stderr: String,
}

/// Runs a command with a time limit. `None` means it was stopped.
fn run_limited(
    cmd: &mut Command,
    stdin: &str,
    limit: Duration,
    cancel: &AtomicBool,
    live: Option<Live>,
) -> Result<Option<Output>> {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("can't start {}", cmd.get_program().to_string_lossy()))?;
    if let Some(mut pipe) = child.stdin.take() {
        let text = stdin.to_string();
        std::thread::spawn(move || pipe.write_all(text.as_bytes()));
    }
    let stdout = drain(child.stdout.take().expect("stdout is piped"), None);
    let stderr = drain(child.stderr.take().expect("stderr is piped"), live);
    let start = Instant::now();
    let mut pause = Duration::from_millis(1);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > limit || cancel.load(Ordering::Relaxed) {
            stop(&mut child);
            return Ok(None);
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(Duration::from_millis(20));
    };
    Ok(Some(Output {
        ok: status.success(),
        status: status.to_string(),
        stdout: stdout.finish(),
        stderr: stderr.finish(),
    }))
}

fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// A pipe that a thread reads to its end.
struct Drain {
    kept: Arc<Mutex<Vec<u8>>>,
    thread: std::thread::JoinHandle<()>,
}

impl Drain {
    /// A process that the exercise left behind can keep the pipe open for ever,
    /// so this doesn't wait long.
    fn finish(self) -> String {
        let start = Instant::now();
        while !self.thread.is_finished() && start.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(1));
        }
        String::from_utf8_lossy(&self.kept.lock().expect("no panic while locked")).into_owned()
    }
}

/// Keeps only the first megabytes: a program in an endless loop can print
/// faster than anyone wants to read.
fn drain(mut pipe: impl Read + Send + 'static, live: Option<Live>) -> Drain {
    let kept = Arc::new(Mutex::new(Vec::new()));
    let shared = kept.clone();
    let thread = std::thread::spawn(move || {
        let mut buf = [0; 16 * 1024];
        while let Ok(n @ 1..) = pipe.read(&mut buf) {
            let mut kept = shared.lock().expect("no panic while locked");
            if kept.len() < 8 << 20 {
                kept.extend_from_slice(&buf[..n]);
            }
            if let Some(live) = &live {
                let text = String::from_utf8_lossy(&buf[..n]);
                if let Some(line) = text.lines().rfind(|l| !l.trim().is_empty()) {
                    *live.lock().expect("no panic while locked") = line.trim().to_string();
                }
            }
        }
    });
    Drain { kept, thread }
}

fn mutant_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("can't read {}", dir.display()))?
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    Ok(files)
}

/// Copies some exercises into a workspace of their own at `dst`.
pub fn overlay(src: &Path, dst: &Path, exercises: &[&Exercise]) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for file in ["Cargo.toml", "Cargo.lock"] {
        // The lock file is only a starting point: Cargo trims it in the copy.
        if file == "Cargo.toml" || (src.join(file).exists() && !dst.join(file).exists()) {
            copy_if_changed(&src.join(file), &dst.join(file))?;
        }
    }
    for e in exercises {
        copy_tree(&src.join(&e.path), &dst.join(&e.path))?;
    }
    Ok(())
}

pub fn copy_tree(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    let entries =
        std::fs::read_dir(src).with_context(|| format!("can't read {}", src.display()))?;
    for entry in entries {
        let entry = entry?;
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            if entry.file_name() != "target" {
                copy_tree(&entry.path(), &to)?;
            }
        } else {
            copy_if_changed(&entry.path(), &to)?;
        }
    }
    Ok(())
}

/// Leaves equal files alone, so that Cargo doesn't build them again.
fn copy_if_changed(src: &Path, dst: &Path) -> Result<()> {
    let new = std::fs::read(src).with_context(|| format!("can't read {}", src.display()))?;
    if std::fs::read(dst).ok().as_ref() != Some(&new) {
        std::fs::write(dst, new).with_context(|| format!("can't write {}", dst.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_libtest_output() {
        let out = "\nrunning 2 tests\ntest a ... ok\ntest b ... FAILED\n\nfailures:\n\n---- b stdout ----\n\nthread 'b' panicked at tests.rs:3:5:\nboom\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\nfailures:\n    b\n\ntest result: FAILED. 1 passed; 1 failed\n";
        let (passed, failed) = parse_tests(out);
        assert_eq!(passed, 1);
        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0].name, "b");
        assert_eq!(failed[0].output, "thread 'b' panicked at tests.rs:3:5:\nboom");
    }

    #[test]
    fn strips_colours() {
        assert_eq!(strip_ansi("\x1b[1m\x1b[31merror\x1b[0m: x"), "error: x");
    }

    #[test]
    fn ignores_trailing_space() {
        assert_eq!(tidy("a  \r\nb\n\n"), "a\nb");
    }
}
