//! `rustling doctor`: finds problems with the setup before they get in the way.

use std::path::Path;
use std::process::Command;

use anyhow::Result;
use ratatui::text::{Line, Span};

use crate::check::{Checker, copy_tree, overlay, target_dir};
use crate::course::Course;
use crate::ui::{self, bad, cmd, good, prose, span, warn};
use crate::{editor, state::State};

enum Verdict {
    Good,
    /// Works, but could be better.
    Tip(String),
    Broken(String),
}
use Verdict::{Broken, Good, Tip};

/// What a program prints, or `None` if it can't be run.
fn ask(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// `rustc 1.95.1 (abc 2026-01-01)` is (1, 94).
fn version(text: &str) -> Option<(u32, u32)> {
    let mut parts = text.split_whitespace().nth(1)?.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

fn free_gigabytes(dir: &Path) -> Option<f64> {
    let dir = dir.to_str()?;
    if cfg!(windows) {
        let drive = dir.trim_start_matches(r"\\?\").chars().next()?;
        let bytes =
            ask("powershell", &["-NoProfile", "-Command", &format!("(Get-PSDrive {drive}).Free")])?;
        return Some(bytes.parse::<f64>().ok()? / 1e9);
    }
    // The fourth number of the last line is the free space in blocks of 1024 bytes.
    let out = ask("df", &["-Pk", dir])?;
    let blocks: f64 = out.lines().last()?.split_whitespace().rev().nth(2)?.parse().ok()?;
    Some(blocks * 1024.0 / 1e9)
}

pub fn run(c: &Course, width: usize) -> Result<bool> {
    let mut ok = true;
    let mut report = |what: String, verdict: Verdict| {
        let (mark, help) = match verdict {
            Good => (span("✓ ", good()), None),
            Tip(help) => (span("! ", warn()), Some(help)),
            Broken(help) => {
                ok = false;
                (span("✗ ", bad()), Some(help))
            }
        };
        ui::print(&[Line::from(vec![mark, Span::raw(what)])]);
        for mut l in help.map(|h| prose(&h, width - 4)).unwrap_or_default() {
            l.spans.insert(0, Span::raw("    "));
            ui::print(&[l]);
        }
    };

    let wanted = env!("CARGO_PKG_RUST_VERSION");
    let need = version(&format!("rustc {wanted}")).unwrap_or_default();
    match ask("rustc", &["--version"]) {
        Some(v) if version(&v).is_some_and(|v| v >= need) => report(v, Good),
        Some(v) => report(
            v,
            Broken(format!("The course needs Rust {wanted} or newer. Run `rustup update`.")),
        ),
        None => report(
            "rustc wasn't found".into(),
            Broken("Install Rust from https://rustup.rs".into()),
        ),
    }
    match ask("cargo", &["--version"]) {
        Some(v) => report(v, Good),
        None => report(
            "cargo wasn't found".into(),
            Broken("Install Rust from https://rustup.rs".into()),
        ),
    }
    match ask("cargo", &["clippy", "--version"]) {
        Some(v) => report(v, Good),
        None => report(
            "Clippy wasn't found".into(),
            Broken("Some exercises need it. Run `rustup component add clippy`.".into()),
        ),
    }

    let dir = c.root.join(".rustling");
    let probe = dir.join("probe");
    match std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&probe, ""))
        .and_then(|()| std::fs::remove_file(&probe))
    {
        Ok(()) => report("Your progress can be saved".into(), Good),
        Err(e) => report(
            "Your progress can't be saved".into(),
            Broken(format!("Can't write to {}: {e}", dir.display())),
        ),
    }
    if let Err(e) = State::load(&c.root) {
        report("Your progress can't be read".into(), Broken(format!("{e:#}")));
    }
    match free_gigabytes(&dir) {
        Some(free) if free < 15.0 => report(
            format!("{free:.0} GB of free disk space"),
            Tip(format!(
                "Compiled crates take a few gigabytes in the later chapters. You can delete `{}` at any time.",
                target_dir(&c.root).display()
            )),
        ),
        Some(free) => report(format!("{free:.0} GB of free disk space"), Good),
        None => {}
    }

    let total = c.exercises.len();
    let missing: Vec<&str> = c
        .exercises
        .iter()
        .filter(|e| {
            e.edit.iter().any(|f| {
                !c.solution_dir(e).join(f).is_file()
                    || !c.originals_dir(e).join(f).is_file()
                    || !c.dir(e).join(f).is_file()
            })
        })
        .map(|e| e.id.as_str())
        .collect();
    let what = format!("{total} exercises in {} chapters", c.chapters.len());
    if missing.is_empty() {
        report(what, Good);
    } else {
        let some = missing[..missing.len().min(5)].join(", ");
        report(
            what,
            Broken(format!(
                "Files of {} are missing, such as {some}. `git status` shows what was deleted, and `git restore <file>` brings it back.",
                ui::count(missing.len(), "exercise")
            )),
        );
    }

    // Solve the first exercise in a copy. This needs the linker, too.
    let e = &c.exercises[0];
    let ws = target_dir(&c.root).with_file_name("doctor");
    let ready = overlay(&c.root.join("exercises"), &ws, &[e])
        .and_then(|()| copy_tree(&c.solution_dir(e), &ws.join(&e.path)));
    let r = Checker::in_workspace(c, ws.clone()).check(e);
    let _ = std::fs::remove_dir_all(ws);
    match ready {
        Ok(()) if r.passed() => {
            report(format!("Compiling and running works ({:.1} s)", r.took.as_secs_f32()), Good)
        }
        Err(e) => report("Compiling doesn't work".into(), Broken(format!("{e:#}"))),
        Ok(()) if r.raw.contains("linker") => {
            let how = match std::env::consts::OS {
                "macos" => "Run `xcode-select --install`.",
                "windows" => {
                    "Install \"Desktop development with C++\" from the Visual Studio Build Tools."
                }
                _ => "Install a C compiler, for example with `sudo apt install build-essential`.",
            };
            report("The linker is missing".into(), Broken(how.into()));
        }
        Ok(()) => report("Compiling doesn't work".into(), Broken(r.raw)),
    }

    match editor::find() {
        Some(e) => report(format!("Editor: {}", e.name()), Good),
        None => report("No editor found".into(), Tip("Set `RUSTLING_EDITOR` (for example to `code`), so that the dashboard can open files for you.".into())),
    }
    if ask("rust-analyzer", &["--version"]).is_none()
        && ask("rustup", &["which", "rust-analyzer"]).is_none()
    {
        report(
            "rust-analyzer is not on your PATH".into(),
            Tip("It shows types and errors while you type. VS Code brings its own with the rust-analyzer extension. For other editors run `rustup component add rust-analyzer`.".into()),
        );
    } else {
        report("rust-analyzer".into(), Good);
    }
    println!();
    if ok {
        ui::say(&format!("You're ready. Start with: {}", cmd("")));
    } else {
        ui::say("Repair what is marked with ✗, then run this again.");
    }
    Ok(ok)
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_versions() {
        assert_eq!(super::version("rustc 1.95.0 (x 2026-01-01)"), Some((1, 94)));
        assert_eq!(super::version("rustc 1.96.0-nightly"), Some((1, 96)));
        assert_eq!(super::version("nonsense"), None);
    }
}
