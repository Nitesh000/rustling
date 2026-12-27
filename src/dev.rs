//! Commands for people who write exercises: `rustling dev ...`.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::check::{Checker, Outcome, copy_tree, overlay, target_dir};
use crate::course::{Course, Exercise, KINDS, Mode};

/// Exercises whose path or id contains the filter. An exact id wins.
fn select<'a>(c: &'a Course, filters: &[String]) -> Result<Vec<&'a Exercise>> {
    let hits: Vec<_> = c
        .exercises
        .iter()
        .filter(|e| {
            filters.is_empty()
                || filters.iter().any(|f| {
                    if c.exercises.iter().any(|x| x.id == *f) {
                        e.id == *f
                    } else {
                        e.path.contains(f.as_str())
                    }
                })
        })
        .collect();
    if hits.is_empty() {
        bail!("nothing matches {}", filters.join(" "));
    }
    Ok(hits)
}

/// Every exercise starts unsolved, and every solution passes.
///
/// Works on copies in the build folder, so it never touches your files, and
/// another chapter with a problem doesn't get in the way.
pub fn verify(c: &Course, filters: &[String], solutions_only: bool) -> Result<()> {
    let chosen = select(c, filters)?;
    let lint = lint(c, &chosen);
    for problem in &lint {
        println!("✗ {problem}");
    }
    let base = target_dir(&c.root).with_file_name("verify");
    let mut bad = lint.len();
    for e in &chosen {
        // One small workspace per chapter keeps Cargo quick and chapters apart.
        let ws = |kind: &str| base.join(kind).join(&c.chapter_of(e).id);
        for kind in ["exercises", "solutions"] {
            if kind == "exercises" && solutions_only {
                continue;
            }
            let dst = ws(kind);
            let _ = std::fs::remove_dir_all(dst.join(&e.path));
            if let Err(err) = overlay(&c.root.join("exercises"), &dst, &[e]) {
                println!("✗ {:<18} {err:#}", e.id);
                bad += 1;
                continue;
            }
            // A leftover of a renamed exercise must not break the workspace.
            prune(&dst, c)?;
            if kind == "solutions" {
                copy_tree(&c.solution_dir(e), &dst.join(&e.path))?;
            }
            let report = Checker::in_workspace(c, dst).check(e);
            match (kind, report.passed()) {
                ("exercises", true) => {
                    println!(
                        "✗ {:<18} the exercise already passes, there is nothing to solve",
                        e.id
                    );
                    bad += 1;
                }
                ("exercises", false) => {
                    println!("· {:<18} starts unsolved: {}", e.id, summary(&report.outcome));
                    if let Outcome::Cargo(why) = &report.outcome {
                        println!("{why}");
                        bad += 1;
                    }
                }
                (_, true) => {
                    println!("✓ {:<18} solution passes in {:.1?}", e.id, report.took);
                    for w in &report.warnings {
                        println!(
                            "  warning in the solution: {} ({}:{})",
                            w.message, w.file, w.line
                        );
                    }
                }
                (_, false) => {
                    println!(
                        "✗ {:<18} the solution fails: {}\n{}",
                        e.id,
                        summary(&report.outcome),
                        report.raw
                    );
                    bad += 1;
                }
            }
        }
    }
    if bad > 0 {
        bail!("{bad} problem(s) in {} exercise(s)", chosen.len());
    }
    println!("\nAll good: {} exercise(s).", chosen.len());
    Ok(())
}

fn prune(ws: &Path, c: &Course) -> Result<()> {
    for chapter in std::fs::read_dir(ws)?.flatten().filter(|d| d.path().is_dir()) {
        for ex in std::fs::read_dir(chapter.path())?.flatten() {
            let path = format!("{}/{}", chapter.file_name().display(), ex.file_name().display());
            if !c.exercises.iter().any(|e| e.path == path) {
                std::fs::remove_dir_all(ex.path())?;
            }
        }
    }
    Ok(())
}

fn summary(o: &Outcome) -> String {
    match o {
        Outcome::Passed => "passed".into(),
        Outcome::Build(d) => {
            let codes: Vec<_> =
                d.iter().map(|d| if d.code.is_empty() { &d.message } else { &d.code }).collect();
            format!(
                "doesn't compile ({})",
                codes.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
            )
        }
        Outcome::Output { .. } => "prints the wrong text".into(),
        Outcome::Crash { status, .. } => format!("crashes ({status})"),
        Outcome::Tests { passed, failed } => {
            format!("{} test(s) fail, {passed} pass", failed.len())
        }
        Outcome::Mutants(m) => {
            format!("{} of {} planted bugs escape", m.iter().filter(|m| !m.caught).count(), m.len())
        }
        Outcome::TestsRejectCorrectCode(f) => format!("{} test(s) fail on correct code", f.len()),
        Outcome::Clippy(d) => format!("Clippy has {} complaint(s)", d.len()),
        Outcome::TimedOut(_) => "takes too long".into(),
        Outcome::Cargo(_) => "Cargo fails".into(),
        Outcome::Cancelled => "cancelled".into(),
    }
}

/// `dev lint`: only what can be found without compiling.
pub fn lint_only(c: &Course, filters: &[String]) -> Result<()> {
    let chosen = select(c, filters)?;
    let problems = lint(c, &chosen);
    for p in &problems {
        println!("✗ {p}");
    }
    if !problems.is_empty() {
        bail!("{} problem(s)", problems.len());
    }
    println!("No mistakes found in {} exercise(s).", chosen.len());
    Ok(())
}

/// Mistakes in the curriculum that can be found without compiling.
pub fn lint(c: &Course, chosen: &[&Exercise]) -> Vec<String> {
    let mut out = vec![];
    let mut crates = HashSet::new();
    if let Ok(text) = std::fs::read_to_string(c.root.join("exercises/Cargo.toml"))
        && let Ok(t) = text.parse::<toml::Table>()
        && let Some(deps) = t["workspace"].get("dependencies").and_then(|d| d.as_table())
    {
        crates.extend(deps.keys().cloned());
    }
    for name in [
        "std",
        "core",
        "alloc",
        "test",
        "tests",
        "proc_macro",
        "build",
        "deps",
        "examples",
        "incremental",
    ] {
        crates.insert(name.to_string());
    }
    for e in chosen {
        let mut say = |m: String| out.push(format!("{}: {m}", e.path));
        if !e.id.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
            || !e.id.starts_with(|ch: char| ch.is_ascii_lowercase())
        {
            say("the id must be snake_case".into());
        }
        if crates.contains(&e.id) {
            say(format!("the id {} is also the name of a crate", e.id));
        }
        if c.exercises.iter().filter(|x| x.id == e.id).count() > 1 {
            say(format!("the id {} is used twice", e.id));
        }
        if !KINDS.contains(&e.kind.as_str()) {
            say(format!("unknown kind {:?}", e.kind));
        }
        if !(1..=5).contains(&e.level) {
            say("level must be 1 to 5".into());
        }
        if !(2..=5).contains(&e.hints.len()) {
            say("needs two to five hints".into());
        }
        if e.edit.is_empty() || e.concepts.is_empty() {
            say("needs edit and concepts".into());
        }
        if e.mode == Mode::Run && e.expect.trim().is_empty() {
            say("mode run needs expect".into());
        }
        if e.mode == Mode::Mutate && e.target.is_empty() {
            say("mode mutate needs target".into());
        }
        let manifest = std::fs::read_to_string(c.dir(e).join("Cargo.toml")).unwrap_or_default();
        match manifest.parse::<toml::Table>() {
            Ok(t)
                if t.get("package").and_then(|p| p.get("name")).and_then(|n| n.as_str())
                    == Some(&e.id) => {}
            _ => say("Cargo.toml is missing, broken, or its package name isn't the id".into()),
        }
        for f in &e.edit {
            if !c.dir(e).join(f).is_file() {
                say(format!("{f} doesn't exist"));
            }
            if !c.solution_dir(e).join(f).is_file() {
                say(format!("the solution has no {f}"));
            }
        }
        if let Some(f) = e.edit.first() {
            let text = std::fs::read_to_string(c.dir(e).join(f)).unwrap_or_default();
            let comment = if f.ends_with(".rs") { "//" } else { "#" };
            if !text.starts_with(&format!("{comment} {}: ", e.id)) {
                say(format!("{f} must start with \"{comment} {}: Title\"", e.id));
            }
            if !text.contains("YOUR TASK") {
                say(format!("{f} must contain \"YOUR TASK\""));
            }
        }
    }
    out
}

/// Copies the files learners edit to `curriculum/originals`, for `reset`, and
/// updates the course table in the README. With `check` it only compares.
pub fn snapshot(c: &Course, check: bool) -> Result<()> {
    let mut stale = vec![];
    let root = c.root.join("curriculum/originals");
    let mut wanted: BTreeMap<PathBuf, Vec<u8>> = BTreeMap::new();
    for e in &c.exercises {
        for f in &e.edit {
            let src = c.dir(e).join(f);
            let data =
                std::fs::read(&src).with_context(|| format!("can't read {}", src.display()))?;
            wanted.insert(c.originals_dir(e).join(f), data);
        }
    }
    for (path, data) in &wanted {
        if std::fs::read(path).ok().as_ref() != Some(data) {
            stale.push(path.strip_prefix(&c.root)?.display().to_string());
        }
    }
    let readme_path = c.root.join("README.md");
    let readme = std::fs::read_to_string(&readme_path).unwrap_or_default();
    let new_readme = with_table(&readme, &course_table(c));
    if readme != new_readme {
        stale.push("README.md".into());
    }
    if check {
        if !stale.is_empty() {
            bail!(
                "run `cargo run -- dev snapshot`, these are out of date:\n  {}",
                stale.join("\n  ")
            );
        }
        println!("Originals and README are up to date.");
        return Ok(());
    }
    let _ = std::fs::remove_dir_all(&root);
    for (path, data) in &wanted {
        std::fs::create_dir_all(path.parent().expect("files have a parent"))?;
        std::fs::write(path, data)?;
    }
    if !readme.is_empty() {
        std::fs::write(&readme_path, new_readme)?;
    }
    println!("Stored {} originals.", wanted.len());
    Ok(())
}

const BEGIN: &str = "<!-- course:begin -->";
const END: &str = "<!-- course:end -->";

fn with_table(readme: &str, table: &str) -> String {
    match (readme.find(BEGIN), readme.find(END)) {
        (Some(a), Some(b)) if a < b => {
            format!("{}\n{table}\n{}", &readme[..a + BEGIN.len()], &readme[b..])
        }
        _ => readme.to_string(),
    }
}

fn course_table(c: &Course) -> String {
    let mut out =
        format!("**{} exercises in {} chapters.**\n", c.exercises.len(), c.chapters.len());
    let mut part = "";
    for (i, ch) in c.chapters.iter().enumerate() {
        if ch.part != part {
            part = &ch.part;
            out.push_str(&format!(
                "\n### {part}\n\n| | Chapter | Exercises | You'll meet |\n|--:|---|--:|---|\n"
            ));
        }
        let mut topics: Vec<&str> = vec![];
        for e in c.in_chapter(ch) {
            if let Some(t) = e.concepts.first()
                && !topics.contains(&t.as_str())
            {
                topics.push(t);
            }
        }
        let (n, id, title) = (i + 1, &ch.id, &ch.title);
        out.push_str(&format!(
            "| {n} | [{title}](exercises/{id}) | {} | {} |\n",
            ch.range.len(),
            topics.join(", ")
        ));
    }
    out
}
