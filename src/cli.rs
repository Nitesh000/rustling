//! The commands.

use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use ratatui::text::{Line, Span};

use crate::check::{Checker, Live, Outcome, Report};
use crate::course::{Course, Exercise};
use crate::state::{Solved, State};
use crate::ui::{
    self, accent, bad, bold, cmd, dim, good, line, plain, print, say, span, title, warn,
};
use crate::{dev, doctor, editor, explain, shots, site, state, tui};

#[derive(Parser)]
#[command(
    name = "rustling",
    version,
    about = "Learn Rust by repairing small programs, in your own editor.\nWithout a command it opens the dashboard, which checks your work on every save.",
    after_help = "An exercise can be given by its name (vectors1), its number (12) or its path.\nWithout one, the commands use your current exercise."
)]
struct Args {
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Open the dashboard
    Tui,
    /// Open the current exercise and check it on every save
    Watch { exercise: Option<String> },
    /// Check an exercise once
    #[command(alias = "run", alias = "test")]
    Check {
        exercise: Option<String>,
        /// Show the untouched output of the compiler and the program
        #[arg(long)]
        raw: bool,
        /// Check everything you have solved so far
        #[arg(long, conflicts_with = "exercise")]
        all: bool,
    },
    /// Show the next hint
    Hint {
        exercise: Option<String>,
        /// Show all hints
        #[arg(long)]
        all: bool,
    },
    /// Show our solution
    Solution {
        exercise: Option<String>,
        /// Don't ask, even if it isn't solved yet
        #[arg(long, short)]
        yes: bool,
    },
    /// Compare your code with our solution
    Diff {
        exercise: Option<String>,
        /// Don't ask, even if it isn't solved yet
        #[arg(long, short)]
        yes: bool,
    },
    /// Go to the next unsolved exercise
    Next,
    /// Make an exercise the current one
    #[command(alias = "start")]
    Goto { exercise: String },
    /// Open an exercise in your editor
    #[command(alias = "edit")]
    Open { exercise: Option<String> },
    /// List the exercises and what you have solved
    #[command(alias = "ls")]
    List {
        /// Part of a chapter's name
        chapter: Option<String>,
    },
    /// Find exercises by name, title or concept
    Search {
        #[arg(required = true)]
        words: Vec<String>,
    },
    /// Show which solved exercises to practise again
    Review {
        #[command(subcommand)]
        action: Option<Review>,
    },
    /// Show your XP, rank, streak and progress in each chapter
    Stats,
    /// Start an exercise over. Your version is backed up first
    Reset { exercise: String },
    /// Explain an error code, such as E0382
    Explain { code: String },
    /// Check that your setup works
    Doctor,
    /// Say hello to Ferris
    Logo,
    /// Tools for people who write exercises
    #[command(subcommand, hide = true)]
    Dev(Dev),
}

#[derive(Subcommand)]
enum Review {
    /// Back up your solution and solve the exercise again. You keep your XP
    Start { exercise: String },
}

#[derive(Subcommand)]
enum Dev {
    /// Check that exercises start unsolved and that their solutions pass
    Verify {
        /// Only exercises whose path contains one of these
        filters: Vec<String>,
        /// Check only the solutions
        #[arg(long)]
        solutions: bool,
    },
    /// Store the original exercises, and update the course table in the README
    Snapshot {
        /// Only say whether they are up to date
        #[arg(long)]
        check: bool,
    },
    /// Look for mistakes in the curriculum, without compiling
    Lint { filters: Vec<String> },
    /// Build the website
    Site {
        dir: PathBuf,
        #[arg(default_value = site::DEFAULT_BASE)]
        base_url: String,
    },
    /// Draw the pictures for the README and the website
    Screenshot { dir: PathBuf },
}

pub fn main() -> ExitCode {
    // Help shows the commands the way they have to be typed.
    let usage = format!("{} [command]", cmd(""));
    let usage =
        if usage.starts_with("cargo") { "cargo run -- [command]".to_string() } else { usage };
    let matches = Args::command().override_usage(usage).get_matches();
    let args = Args::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    match run(args.command.unwrap_or(Cmd::Tui)) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

struct App {
    c: Course,
    s: State,
    width: usize,
}

/// Runs a command. `false` means that a check failed.
fn run(command: Cmd) -> Result<bool> {
    match command {
        Cmd::Logo => {
            print(&ui::banner());
            say("\nEvery expert started with a program that didn't compile.");
            return Ok(true);
        }
        Cmd::Explain { code } => return explain_code(&code),
        _ => {}
    }
    let c = Course::find()?;
    if let Cmd::Dev(command) = command {
        return match command {
            Dev::Verify { filters, solutions } => dev::verify(&c, &filters, solutions),
            Dev::Snapshot { check } => dev::snapshot(&c, check),
            Dev::Lint { filters } => dev::lint_only(&c, &filters),
            Dev::Screenshot { dir } => shots::write(&c, &dir),
            Dev::Site { dir, base_url } => site::build(&c, &dir, &base_url),
        }
        .map(|()| true);
    }
    let s = State::load(&c.root)?;
    let mut app = App { c, s, width: ui::width() };
    match command {
        Cmd::Tui => app.dashboard(None, false),
        Cmd::Watch { exercise } => app.dashboard(exercise, true),
        Cmd::Check { all: true, .. } => app.check_solved(),
        Cmd::Check { exercise, raw, .. } => app.check(exercise, raw),
        Cmd::Hint { exercise, all } => app.hint(exercise, all),
        Cmd::Solution { exercise, yes } => app.solution(exercise, yes, false),
        Cmd::Diff { exercise, yes } => app.solution(exercise, yes, true),
        Cmd::Next => app.next(),
        Cmd::Goto { exercise } => {
            let e = app.pick(Some(exercise))?;
            app.show(&e)
        }
        Cmd::Open { exercise } => app.open(exercise),
        Cmd::List { chapter } => app.list(chapter),
        Cmd::Search { words } => app.search(&words),
        Cmd::Review { action: None } => app.reviews(),
        Cmd::Review { action: Some(Review::Start { exercise }) } => app.reset(&exercise, true),
        Cmd::Stats => app.stats(),
        Cmd::Reset { exercise } => app.reset(&exercise, false),
        Cmd::Doctor => doctor::run(&app.c, app.width),
        Cmd::Logo | Cmd::Explain { .. } | Cmd::Dev(_) => unreachable!("handled above"),
    }
}

impl App {
    /// `watch` starts with the exercise, the dashboard with the whole course.
    fn dashboard(self, name: Option<String>, watch: bool) -> Result<bool> {
        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            bail!("the dashboard needs a terminal. Try `{}` or `{}`", cmd("check"), cmd("--help"));
        }
        let start = if watch { Some(self.pick(name)?.number - 1) } else { None };
        tui::run(self.c, self.s, start)?;
        Ok(true)
    }

    fn pick(&self, name: Option<String>) -> Result<Exercise> {
        match name {
            Some(name) => self.c.get(&name).cloned(),
            None => Ok(self.s.current_exercise(&self.c).clone()),
        }
    }

    fn run_check(&self, e: &Exercise) -> Report {
        let live = Live::default();
        let _progress = ui::Progress::start(live.clone());
        Checker::new(&self.c).live(live).check(e)
    }

    fn check(&mut self, name: Option<String>, raw: bool) -> Result<bool> {
        let e = self.pick(name)?;
        print(&ui::header(&self.c, &e));
        print(&[line(self.c.main_file(&e), accent()), Line::default()]);
        let r = self.run_check(&e);
        self.s.current.clone_from(&e.id);
        self.s.advanced = false;
        if raw {
            println!("{}\n", r.raw.trim_end());
        }
        print(&ui::result(&self.c, &e, &r, self.width));
        println!();
        if r.passed() {
            self.solved(&e);
        } else {
            if !matches!(r.outcome, Outcome::Cargo(_)) {
                self.s.record(&e.id).attempts += 1;
            }
            print(&[line(format!("Stuck? {}", cmd(&format!("hint {}", e.id))), dim())]);
        }
        self.s.save()?;
        Ok(r.passed())
    }

    /// Records a pass and says what comes next.
    fn solved(&mut self, e: &Exercise) {
        match self.s.mark_solved(e) {
            Solved::First(xp) => {
                let mut l = ui::stats_line(&self.c, &self.s, 20);
                l.spans.insert(0, span(format!("+{xp} XP   "), warn().bold()));
                print(&[l]);
            }
            Solved::Review => {
                print(&[line("Reviewed! It comes back later, after a longer break.", good())])
            }
            Solved::Again => {}
        }
        let ch = self.c.chapter_of(e);
        if self.s.solved_in(self.c.in_chapter(ch)) == ch.range.len() {
            print(&[line(format!("Chapter complete: {}", ch.title), good().bold())]);
        }
        print(&[line(format!("Compare with ours: {}", cmd(&format!("diff {}", e.id))), dim())]);
        let Some(next) = self.s.next_unsolved(&self.c, Some(e)) else {
            print(&[line(
                "\nThat was the last one. You finished the whole course!",
                good().bold(),
            )]);
            return;
        };
        self.s.current.clone_from(&next.id);
        self.s.advanced = true;
        let place = span(format!("  {}", self.c.main_file(next)), accent());
        print(&[Line::from(vec![Span::raw("Next up: "), span(&next.title, bold()), place])]);
    }

    fn check_solved(&mut self) -> Result<bool> {
        let mut failed = 0;
        for e in self.c.exercises.iter().filter(|e| self.s.solved(&e.id)) {
            let r = self.run_check(e);
            let (mark, style) = if r.passed() { ("✓", good()) } else { ("✗", bad()) };
            print(&[Line::from(vec![
                span(mark, style),
                Span::raw(format!(" {:<20}", e.id)),
                span(&e.title, dim()),
            ])]);
            failed += usize::from(!r.passed());
        }
        if failed > 0 {
            say(&format!("\n{} no longer pass.", ui::count(failed, "solved exercise")));
        } else {
            say("\nEverything you solved still passes.");
        }
        Ok(failed == 0)
    }

    fn hint(&mut self, name: Option<String>, all: bool) -> Result<bool> {
        let e = self.pick(name)?;
        let r = self.s.record(&e.id);
        r.hints = if all { e.hints.len() } else { (r.hints + 1).min(e.hints.len()) };
        let shown = r.hints;
        print(&ui::header(&self.c, &e));
        println!();
        print(&ui::hints(&e, shown, self.width));
        let text = match e.hints.len() - shown {
            0 => format!(
                "That was the last hint. Still stuck? {}",
                cmd(&format!("solution {}", e.id))
            ),
            n => format!("{n} more. Run the command again for the next one."),
        };
        print(&[Line::default(), line(text, dim())]);
        self.s.save()?;
        Ok(true)
    }

    /// Shows our solution, or how it differs from the learner's code.
    fn solution(&mut self, name: Option<String>, yes: bool, compare: bool) -> Result<bool> {
        let e = self.pick(name)?;
        let early = !self.s.may_see_solution(&e.id);
        if early {
            let first = if self.s.solved(&e.id) {
                "You are practising this one again."
            } else {
                "You haven't solved it yet, and looking now halves its XP."
            };
            if !yes && !confirm(&format!("{first} A hint may be enough. Show the solution?"))? {
                return Ok(true);
            }
            self.s.record(&e.id).peeked = true;
            self.s.save()?;
        }
        print(&if compare { ui::comparison(&self.c, &e) } else { ui::solution(&self.c, &e) });
        if early {
            print(&[
                Line::default(),
                line("Now close it and write it from memory. That is how it sticks.", dim()),
            ]);
        }
        Ok(true)
    }

    fn next(&mut self) -> Result<bool> {
        let current = self.s.current_exercise(&self.c).clone();
        if self.s.advanced && !self.s.solved(&current.id) {
            return self.show(&current); // `check` already moved on, so don't skip one
        }
        match self.s.next_unsolved(&self.c, Some(&current)).cloned() {
            Some(e) => self.show(&e),
            None => {
                say("Nothing left: you solved everything!");
                Ok(true)
            }
        }
    }

    /// Makes an exercise the current one.
    fn show(&mut self, e: &Exercise) -> Result<bool> {
        self.s.current.clone_from(&e.id);
        self.s.advanced = false;
        print(&ui::header(&self.c, e));
        print(&[
            Line::default(),
            Line::from(vec![Span::raw("Edit   "), span(self.c.main_file(e), accent())]),
            Line::from(vec![Span::raw("Check  "), span(cmd("check"), accent())]),
        ]);
        self.s.save()?;
        Ok(true)
    }

    fn open(&mut self, name: Option<String>) -> Result<bool> {
        let e = self.pick(name)?;
        let file = self.c.main_file(&e);
        let Some(ed) = editor::find() else {
            bail!(
                "no editor found. Set RUSTLING_EDITOR (for example to \"code\"), or open {file} yourself"
            )
        };
        self.show(&e)?;
        let status = ed.command(&self.c.root.join(&file)).status();
        let status = status.with_context(|| format!("can't start your editor, {}", ed.name()))?;
        Ok(status.success())
    }

    fn row(&self, e: &Exercise) -> Line<'static> {
        let current = self.s.current_exercise(&self.c);
        let style = if e.id == current.id { bold() } else { plain() };
        Line::from(vec![
            Span::raw("  "),
            ui::mark(&self.s, e, current),
            span(format!(" {:>3}  ", e.number), dim()),
            span(format!("{:<22} ", e.id), style),
            span(&e.title, dim()),
        ])
    }

    fn list(&self, chapter: Option<String>) -> Result<bool> {
        let wanted = chapter.unwrap_or_default().to_lowercase();
        let mut out = vec![];
        for ch in &self.c.chapters {
            if !format!("{} {}", ch.id, ch.title).to_lowercase().contains(&wanted) {
                continue;
            }
            let all = self.c.in_chapter(ch);
            let done = format!("  {}/{}", self.s.solved_in(all), all.len());
            out.extend([
                Line::default(),
                Line::from(vec![span(&ch.title, title()), span(done, dim())]),
            ]);
            out.extend(all.iter().map(|e| self.row(e)));
        }
        if out.is_empty() {
            bail!("no chapter matches \"{wanted}\"");
        }
        out.extend([
            Line::default(),
            line("✓ solved   ▶ current   ◐ started   ↻ due for review", dim()),
        ]);
        print(&out);
        Ok(true)
    }

    fn search(&self, words: &[String]) -> Result<bool> {
        let hits = search(&self.c, &words.join(" "));
        if hits.is_empty() {
            say(&format!("Nothing matches \"{}\".", words.join(" ")));
            return Ok(false);
        }
        print(&hits.iter().map(|e| self.row(e)).collect::<Vec<_>>());
        Ok(true)
    }

    fn reviews(&self) -> Result<bool> {
        let due = self.s.due(&self.c);
        if let Some(first) = due.first() {
            say(&format!(
                "{} due for review. Solving again after a break is how it stays in your head.\n",
                ui::count(due.len(), "exercise")
            ));
            print(&due.iter().map(|e| self.row(e)).collect::<Vec<_>>());
            say(&format!("\nPractise one: {}", cmd(&format!("review start {}", first.id))));
            return Ok(true);
        }
        let next = self
            .c
            .exercises
            .iter()
            .filter_map(|e| Some((self.s.due_at(&e.id)?, e)))
            .min_by_key(|(t, _)| *t);
        match next {
            Some((time, e)) => {
                say(&format!("Nothing to review today. Next: {} on {}.", e.id, state::date(time)))
            }
            None => say(
                "Nothing to review yet. Exercises come back 3, 7, 21 and 60 days after you solved them.",
            ),
        }
        Ok(true)
    }

    fn stats(&self) -> Result<bool> {
        let (done, all) = (self.s.solved_in(&self.c.exercises), self.c.exercises.len());
        let mut out = vec![ui::stats_line(&self.c, &self.s, 24)];
        if let Some((rank, missing)) = state::next_rank(done, all) {
            out.push(line(
                format!("Next rank: {rank}, after {}", ui::count(missing, "more exercise")),
                dim(),
            ));
        }
        if let n @ 1.. = self.s.due(&self.c).len() {
            out.push(line(
                format!("{} due for review: {}", ui::count(n, "exercise"), cmd("review")),
                warn(),
            ));
        }
        let mut part = "";
        for ch in &self.c.chapters {
            if ch.part != part {
                part = &ch.part;
                out.extend([Line::default(), line(part, bold())]);
            }
            let done = self.s.solved_in(self.c.in_chapter(ch));
            let mut l = vec![Span::raw(format!("  {:<30} ", ch.title))];
            l.extend(ui::bar(done, ch.range.len(), 20));
            l.push(span(format!(" {done}/{}", ch.range.len()), dim()));
            out.push(Line::from(l));
        }
        print(&out);
        Ok(true)
    }

    fn reset(&mut self, name: &str, review: bool) -> Result<bool> {
        let e = self.c.get(name)?.clone();
        let solved = self.s.solved(&e.id);
        if review && !solved {
            bail!("{} isn't solved yet, so there is nothing to review", e.id);
        }
        let backup = self.c.reset(&e)?;
        self.s.start_over(&e.id);
        self.s.save()?;
        print(&[Line::from(vec![
            span("✓ ", good()),
            Span::raw(format!("{} is back at its start.", e.id)),
        ])]);
        if let Some(dir) = backup {
            print(&[line(format!("  Your version is in {}", dir.display()), dim())]);
        }
        if solved {
            print(&[line("  You keep its XP.", dim())]);
        }
        println!();
        self.show(&e)
    }
}

/// Exercises in which every word appears somewhere.
pub fn search<'a>(c: &'a Course, words: &str) -> Vec<&'a Exercise> {
    let words = words.to_lowercase();
    let matches = |e: &&Exercise| {
        let ch = c.chapter_of(e);
        let text = format!(
            "{} {} {} {} {} {}",
            e.number,
            e.id,
            e.title,
            e.kind,
            ch.title,
            e.concepts.join(" ")
        );
        let text = text.to_lowercase();
        words.split_whitespace().all(|w| text.contains(w))
    };
    c.exercises.iter().filter(matches).collect()
}

fn confirm(question: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() {
        bail!("{question} Add --yes to see it");
    }
    print!("{question} [y/N] ");
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}

fn explain_code(code: &str) -> Result<bool> {
    let code = explain::normalize(code);
    let known = explain::code(&code);
    if let Some(tip) = &known {
        print(&[line(&code, title()), Line::default()]);
        print(&ui::prose(&tip.why, ui::width()));
        println!();
        print(&ui::prose(&format!("→ {}", tip.fix), ui::width()));
        println!();
    } else {
        say(&format!("We have no explanation for {code}."));
    }
    print(&[line(format!("The official text with examples: rustc --explain {code}"), dim())]);
    Ok(known.is_some())
}
