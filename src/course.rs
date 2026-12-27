//! The curriculum: chapters and exercises, read from `curriculum/*.toml`.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Run the program and compare what it prints with `expect`.
    Run,
    /// Run the tests.
    Test,
    /// Run the learner's tests on correct code and on code with planted bugs.
    Mutate,
}

pub const KINDS: [&str; 8] =
    ["fix", "complete", "predict", "debug", "write tests", "optimize", "refactor", "project"];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exercise {
    /// Unique name, which is also the name of the Cargo package.
    pub id: String,
    /// Folder inside the chapter's folder.
    pub dir: String,
    pub title: String,
    pub kind: String,
    pub mode: Mode,
    /// Difficulty from 1 to 5.
    pub level: u8,
    /// The files the learner changes. All others are off limits.
    pub edit: Vec<String>,
    pub concepts: Vec<String>,
    #[serde(default)]
    pub docs: Vec<String>,
    pub hints: Vec<String>,
    /// What the program has to print (mode `run`).
    #[serde(default)]
    pub expect: String,
    /// Text typed into the program (mode `run`).
    #[serde(default)]
    pub stdin: String,
    /// Command line arguments (mode `run`).
    #[serde(default)]
    pub args: Vec<String>,
    /// The file that planted bugs replace (mode `mutate`).
    #[serde(default)]
    pub target: String,
    /// Build with optimizations.
    #[serde(default)]
    pub release: bool,
    /// Also run the examples in doc comments.
    #[serde(default)]
    pub doctest: bool,
    /// Also demand that Clippy has nothing to say.
    #[serde(default)]
    pub clippy: bool,

    /// Position in the whole course, from 1.
    #[serde(skip)]
    pub number: usize,
    /// Index into [`Course::chapters`].
    #[serde(skip)]
    pub chapter: usize,
    /// `chapter id/dir`, the path below `exercises`, `solutions` and `curriculum/originals`.
    #[serde(skip)]
    pub path: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chapter {
    pub id: String,
    pub title: String,
    pub part: String,
    pub summary: String,
    #[serde(default, rename = "exercise")]
    raw: Vec<Exercise>,
    /// Positions of this chapter's exercises in [`Course::exercises`].
    #[serde(skip)]
    pub range: std::ops::Range<usize>,
}

#[derive(Clone, Debug)]
pub struct Course {
    pub root: PathBuf,
    pub chapters: Vec<Chapter>,
    pub exercises: Vec<Exercise>,
}

impl Course {
    /// Finds the course in the current directory or above it.
    pub fn find() -> Result<Course> {
        let cwd = std::env::current_dir()?;
        let here =
            cwd.ancestors().find(|d| d.join("curriculum").is_dir() && d.join("exercises").is_dir());
        let built_in = Path::new(env!("CARGO_MANIFEST_DIR"));
        match here {
            Some(root) => Course::load(root),
            None if built_in.join("curriculum").is_dir() => Course::load(built_in),
            None => bail!("can't find the course. Run rustling inside the folder you cloned"),
        }
    }

    pub fn load(root: &Path) -> Result<Course> {
        let dir = root.join("curriculum");
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
            .with_context(|| format!("can't read {}", dir.display()))?
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml"))
            .collect();
        files.sort();

        let mut course = Course { root: root.to_path_buf(), chapters: vec![], exercises: vec![] };
        for file in files {
            let text = std::fs::read_to_string(&file)?;
            let mut ch: Chapter =
                toml::from_str(&text).with_context(|| format!("in {}", file.display()))?;
            let start = course.exercises.len();
            for mut e in std::mem::take(&mut ch.raw) {
                e.number = course.exercises.len() + 1;
                e.chapter = course.chapters.len();
                e.path = format!("{}/{}", ch.id, e.dir);
                course.exercises.push(e);
            }
            ch.range = start..course.exercises.len();
            course.chapters.push(ch);
        }
        if course.exercises.is_empty() {
            bail!("{} has no exercises", dir.display());
        }
        Ok(course)
    }

    pub fn chapter_of(&self, e: &Exercise) -> &Chapter {
        &self.chapters[e.chapter]
    }

    pub fn in_chapter(&self, ch: &Chapter) -> &[Exercise] {
        &self.exercises[ch.range.clone()]
    }

    /// Finds an exercise by id, number or path.
    pub fn get(&self, name: &str) -> Result<&Exercise> {
        let clean = name.replace('\\', "/");
        let found = self.exercises.iter().find(|e| {
            e.id == clean
                || e.number.to_string() == clean
                || clean.contains(&format!("{}/", e.path))
                || clean.trim_end_matches('/').ends_with(&e.path)
        });
        if let Some(e) = found {
            return Ok(e);
        }
        let near: Vec<&str> = self
            .exercises
            .iter()
            .filter(|e| {
                e.id.contains(&clean) || e.title.to_lowercase().contains(&clean.to_lowercase())
            })
            .take(5)
            .map(|e| e.id.as_str())
            .collect();
        if near.is_empty() {
            bail!(
                "there is no exercise called \"{name}\". `{}` shows them all",
                crate::ui::cmd("list")
            )
        }
        bail!("there is no exercise called \"{name}\". Did you mean {}?", near.join(", "))
    }

    /// Folder of an exercise.
    pub fn dir(&self, e: &Exercise) -> PathBuf {
        self.root.join("exercises").join(&e.path)
    }

    pub fn solution_dir(&self, e: &Exercise) -> PathBuf {
        self.root.join("solutions").join(&e.path)
    }

    pub fn originals_dir(&self, e: &Exercise) -> PathBuf {
        self.root.join("curriculum/originals").join(&e.path)
    }

    /// Path of the first file to edit, relative to the root, with forward slashes.
    pub fn main_file(&self, e: &Exercise) -> String {
        format!("exercises/{}/{}", e.path, e.edit[0])
    }

    /// Whether the learner changed something. `None` if there is no original to compare with.
    pub fn touched(&self, e: &Exercise) -> Option<bool> {
        let mut changed = false;
        for f in &e.edit {
            let original = std::fs::read_to_string(self.originals_dir(e).join(f)).ok()?;
            let mine = std::fs::read_to_string(self.dir(e).join(f)).unwrap_or_default();
            // Git on Windows may have changed the line endings.
            changed |= !original.lines().eq(mine.lines());
        }
        Some(changed)
    }

    /// Puts the original files back. Returns where the learner's version is
    /// kept, if it was different.
    pub fn reset(&self, e: &Exercise) -> Result<Option<PathBuf>> {
        let originals = self.originals_dir(e);
        let mut files = vec![];
        for f in &e.edit {
            let from = originals.join(f);
            files.push((
                f,
                std::fs::read(&from).with_context(|| format!("can't read {}", from.display()))?,
            ));
        }
        let mut backup = None;
        if self.touched(e) != Some(false) {
            let base = self.root.join(".rustling/backup").join(&e.id);
            let dir = (1..)
                .map(|n| base.join(n.to_string()))
                .find(|d| !d.exists())
                .expect("numbers never end");
            for f in e.edit.iter().filter(|f| self.dir(e).join(f).is_file()) {
                let to = dir.join(f);
                std::fs::create_dir_all(to.parent().expect("files have a folder"))?;
                std::fs::copy(self.dir(e).join(f), &to)
                    .context("can't make a backup, so nothing was changed")?;
            }
            backup = Some(dir.strip_prefix(&self.root).unwrap_or(&dir).to_path_buf());
        }
        for (f, data) in files {
            let to = self.dir(e).join(f);
            std::fs::create_dir_all(to.parent().expect("files have a folder"))?;
            std::fs::write(&to, data).with_context(|| format!("can't write {}", to.display()))?;
        }
        Ok(backup)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A small course that needs no files: two chapters with three exercises.
    pub fn demo() -> Course {
        let chapter = |id: &str, title: &str, part: &str, ids: &[(&str, u8)]| {
            let mut text = format!(
                "id = {id:?}\ntitle = {title:?}\npart = {part:?}\nsummary = \"About `{title}`.\"\n"
            );
            for (id, level) in ids {
                text.push_str(&format!(
                    "[[exercise]]\nid = {id:?}\ndir = {id:?}\ntitle = \"Title of {id}\"\nkind = \"fix\"\nmode = \"test\"\n\
                     level = {level}\nedit = [\"{id}.rs\"]\nconcepts = [\"moves\"]\nhints = [\"First hint\", \"Second hint\"]\n"
                ));
            }
            text
        };
        let dir = std::env::temp_dir().join(format!(
            "rustling-demo-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(dir.join("curriculum")).unwrap();
        let one = chapter("01_basics", "Basics", "Foundations", &[("hello", 1), ("moves", 2)]);
        let two = chapter("02_async", "Async with Tokio", "Advanced Rust", &[("tasks", 4)]);
        std::fs::write(dir.join("curriculum/01_basics.toml"), one).unwrap();
        std::fs::write(dir.join("curriculum/02_async.toml"), two).unwrap();
        let c = Course::load(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        c
    }

    #[test]
    fn finds_exercises_by_id_number_and_path() {
        let c = demo();
        for name in [
            "moves",
            "2",
            "exercises/01_basics/moves",
            "./exercises/01_basics/moves/moves.rs",
            r"01_basics\moves",
        ] {
            assert_eq!(c.get(name).unwrap().id, "moves", "{name}");
        }
        assert!(c.get("move").unwrap_err().to_string().contains("moves"));
        assert_eq!(c.chapter_of(&c.exercises[2]).id, "02_async");
    }

    #[test]
    fn reset_keeps_a_backup() {
        let mut c = demo();
        c.root = std::env::temp_dir().join(format!("rustling-reset-{}", std::process::id()));
        let e = c.exercises[0].clone();
        let (mine, original) = (c.dir(&e).join("hello.rs"), c.originals_dir(&e).join("hello.rs"));
        assert!(c.reset(&e).is_err(), "without an original nothing may change");
        for f in [&mine, &original] {
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        }
        std::fs::write(&original, "old\n").unwrap();
        std::fs::write(&mine, "old\r\n").unwrap();
        assert_eq!(c.touched(&e), Some(false));
        assert_eq!(c.reset(&e).unwrap(), None);
        std::fs::write(&mine, "new").unwrap();
        let backup = c.reset(&e).unwrap().unwrap();
        assert_eq!(std::fs::read_to_string(c.root.join(backup).join("hello.rs")).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(&mine).unwrap(), "old\n");
        std::fs::remove_dir_all(&c.root).unwrap();
    }
}
