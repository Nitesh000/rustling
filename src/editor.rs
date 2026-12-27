//! Opens files in the editor the learner uses.

use std::path::Path;
use std::process::{Command, Stdio};

/// Editors with a window of their own. All others take over the terminal.
const WINDOWED: [&str; 16] = [
    "code",
    "code-insiders",
    "codium",
    "cursor",
    "windsurf",
    "zed",
    "subl",
    "rustrover",
    "clion",
    "idea",
    "fleet",
    "gedit",
    "kate",
    "gvim",
    "notepad",
    "notepad++",
];

pub struct Editor {
    args: Vec<String>,
    pub takes_over: bool,
}

/// The editor to use: `RUSTLING_EDITOR`, the editor whose terminal we run in,
/// `VISUAL`, `EDITOR`, or VS Code if it is installed.
pub fn find() -> Option<Editor> {
    let var = |name| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
    let host = || match (var("TERM_PROGRAM").as_deref(), var("ZED_TERM")) {
        (Some("vscode"), _) => {
            // Forks of VS Code say "vscode" too. Their paths give them away.
            let hints = var("VSCODE_GIT_ASKPASS_NODE").unwrap_or_default().to_lowercase();
            let fork = ["cursor", "windsurf", "codium"].into_iter().find(|f| hints.contains(f));
            fork.into_iter().chain(["code"]).find(|c| installed(c)).map(String::from)
        }
        (_, Some(_)) => Some("zed".to_string()),
        _ => None,
    };
    let name = var("RUSTLING_EDITOR")
        .or_else(host)
        .or_else(|| var("VISUAL"))
        .or_else(|| var("EDITOR"))
        .or_else(|| installed("code").then(|| "code".to_string()))?;
    Some(Editor::new(&name))
}

impl Editor {
    fn new(command: &str) -> Editor {
        // A path with spaces is one word, everything else is a command with options.
        let mut args: Vec<String> = if Path::new(command).is_file() {
            vec![command.to_string()]
        } else {
            command.split_whitespace().map(String::from).collect()
        };
        let base = base_name(&args[0]);
        if WINDOWED[..5].contains(&base.as_str()) && args.len() == 1 {
            args.push("-r".to_string()); // reuse the open window
        }
        Editor { takes_over: !WINDOWED.contains(&base.as_str()), args }
    }

    pub fn name(&self) -> String {
        base_name(&self.args[0])
    }

    /// The command that opens a file.
    pub fn command(&self, file: &Path) -> Command {
        // `code` is a batch file on Windows, and only cmd can start those.
        let mut cmd = if cfg!(windows) && !self.takes_over {
            let mut cmd = Command::new("cmd");
            cmd.arg("/C").arg(&self.args[0]);
            cmd
        } else {
            Command::new(&self.args[0])
        };
        cmd.args(&self.args[1..]).arg(file);
        if !self.takes_over {
            cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        }
        cmd
    }
}

fn base_name(program: &str) -> String {
    let file = program.rsplit(['/', '\\']).next().unwrap_or(program).to_lowercase();
    file.trim_end_matches(".exe").trim_end_matches(".cmd").to_string()
}

pub fn installed(program: &str) -> bool {
    let names = [program.to_string(), format!("{program}.exe"), format!("{program}.cmd")];
    std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).any(|dir| names.iter().any(|n| dir.join(n).is_file()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_who_needs_the_terminal() {
        assert!(Editor::new("vim -p").takes_over);
        let code = Editor::new("/usr/bin/code");
        assert!(!code.takes_over);
        assert_eq!(code.args[1..], ["-r"]);
        assert_eq!(base_name(r"C:\Tools\Code.cmd"), "code");
    }
}
