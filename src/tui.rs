//! The dashboard: a map of the course, and a workbench that checks the current
//! exercise whenever you save it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant, SystemTime};

use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Padding, Paragraph};
use ratatui::{DefaultTerminal, Frame};

use crate::check::{Checker, Live, Outcome, Report};
use crate::course::{Course, Exercise};
use crate::logo::{Mood, ferris};
use crate::state::{self, Solved, State};
use crate::ui::{self, Lines, accent, bold, dim, good, line, plain, span, theme, title, warn};
use crate::{cli, editor};

const TICK: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pane {
    Task,
    Result,
    Hints,
    Solution,
    Diff,
    Raw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Question {
    Solution,
    Reset,
}

/// A check that is running.
struct Job {
    cancel: Arc<AtomicBool>,
    live: Live,
    result: Receiver<Report>,
}

/// Size and time of each file that the learner edits.
type Fingerprint = Vec<Option<(u64, SystemTime)>>;

pub struct App {
    c: Course,
    s: State,

    // The map
    cursor: usize,
    filter: String,
    filtering: bool,
    /// Show only what is due for review.
    due_only: bool,

    // The workbench
    working: bool,
    ex: usize,
    report: Option<Report>,
    job: Option<Job>,
    files: Fingerprint,
    pane: Pane,
    scroll: usize,
    question: Option<Question>,
    message: String,
    solved: Option<Solved>,
    /// The lines of the pane for a width, so that they aren't made for each frame.
    content: Option<(usize, Lines)>,

    help: bool,
    /// When the celebration began, in ticks.
    party: Option<usize>,
    tick: usize,
    open_editor: bool,
    quit: bool,
    /// Never start a check. For tests and pictures.
    dry: bool,
}

/// Runs the dashboard. `start` opens an exercise at once.
pub fn run(c: Course, s: State, start: Option<usize>) -> Result<()> {
    let mut app = App::new(c, s);
    if let Some(i) = start {
        app.enter(i);
    }
    // This also restores the terminal if the program panics.
    let mut terminal = ratatui::try_init()?;
    let result = app.main_loop(&mut terminal);
    ratatui::restore();
    app.stop();
    result?;
    app.s.save()
}

impl App {
    pub fn new(c: Course, s: State) -> App {
        let ex = s.current_exercise(&c).number - 1;
        App {
            c,
            s,
            cursor: ex,
            filter: String::new(),
            filtering: false,
            due_only: false,
            working: false,
            ex,
            report: None,
            job: None,
            files: vec![],
            pane: Pane::Result,
            scroll: 0,
            question: None,
            message: String::new(),
            solved: None,
            content: None,
            help: false,
            party: None,
            tick: 0,
            open_editor: false,
            quit: false,
            dry: false,
        }
    }

    fn main_loop(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let mut last = Instant::now();
        let mut redraw = true;
        while !self.quit {
            if redraw {
                terminal.draw(|f| self.draw(f))?;
                redraw = false;
            }
            if event::poll(TICK.saturating_sub(last.elapsed()))? {
                match event::read()? {
                    // Windows also reports when a key is released.
                    Event::Key(k) if k.kind != KeyEventKind::Release => self.key(k),
                    _ => {}
                }
                redraw = true;
            }
            if self.open_editor {
                self.open_editor = false;
                self.edit(terminal)?;
            }
            if last.elapsed() >= TICK {
                last = Instant::now();
                redraw |= self.on_tick();
            }
        }
        Ok(())
    }

    /// Ten times a second. Returns whether something changed on the screen.
    fn on_tick(&mut self) -> bool {
        self.tick += 1;
        let mut changed =
            self.party.is_some() || self.job.is_some() || self.blinks() || self.tick % 40 == 2;
        if self.working && self.tick.is_multiple_of(3) {
            let now = self.fingerprint();
            // Some editors delete the file for a moment while they save it.
            if now != self.files && now.iter().all(Option::is_some) {
                self.message.clear();
                self.show(Pane::Result);
                self.check();
                changed = true;
            }
        }
        match self.job.as_ref().map(|j| j.result.try_recv()) {
            Some(Ok(report)) => {
                self.finish(report);
                changed = true;
            }
            Some(Err(TryRecvError::Disconnected)) => self.job = None,
            _ => {}
        }
        changed
    }

    fn blinks(&self) -> bool {
        self.tick % 40 < 2
    }

    // --- what happens ------------------------------------------------------

    fn e(&self) -> &Exercise {
        &self.c.exercises[self.ex]
    }

    fn visible(&self) -> Vec<usize> {
        let hits =
            if self.due_only { self.s.due(&self.c) } else { cli::search(&self.c, &self.filter) };
        let mut hits: Vec<usize> = hits.iter().map(|e| e.number - 1).collect();
        hits.sort_unstable();
        hits
    }

    fn selected(&self) -> Option<usize> {
        self.visible().get(self.cursor).copied()
    }

    /// Goes to an exercise on the map.
    fn focus(&mut self, i: usize) {
        self.filter.clear();
        self.filtering = false;
        self.due_only = false;
        self.cursor = i;
    }

    /// Opens an exercise on the workbench and checks it.
    fn enter(&mut self, i: usize) {
        self.focus(i);
        self.working = true;
        self.ex = i;
        self.report = None;
        self.solved = None;
        self.question = None;
        self.message.clear();
        let id = self.e().id.clone();
        self.s.current.clone_from(&id);
        self.s.advanced = false;
        self.save();
        // Before the first change the task is more useful than its errors.
        let fresh = self.c.touched(self.e()) == Some(false);
        self.show(if fresh { Pane::Task } else { Pane::Result });
        self.check();
    }

    fn save(&mut self) {
        if let Err(e) = self.s.save() {
            self.message = format!("{e:#}");
        }
    }

    fn show(&mut self, pane: Pane) {
        self.pane = pane;
        self.scroll = 0;
        self.content = None;
    }

    fn fingerprint(&self) -> Fingerprint {
        let dir = self.c.dir(self.e());
        let look = |f: &String| {
            let meta = std::fs::metadata(dir.join(f)).ok()?;
            Some((meta.len(), meta.modified().ok()?))
        };
        self.e().edit.iter().map(look).collect()
    }

    /// Starts a check, and stops one that is still running.
    fn check(&mut self) {
        self.stop();
        self.files = self.fingerprint();
        self.content = None;
        if self.dry {
            return;
        }
        let (send, result) = channel();
        let (cancel, live) = (Arc::<AtomicBool>::default(), Live::default());
        let checker = Checker::new(&self.c).cancel_flag(cancel.clone()).live(live.clone());
        let e = self.e().clone();
        std::thread::spawn(move || {
            let _ = send.send(checker.check(&e));
        });
        self.job = Some(Job { cancel, live, result });
    }

    fn stop(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
            // Long enough for the check to stop the programs it started.
            let _ = job.result.recv_timeout(Duration::from_millis(200));
        }
    }

    fn finish(&mut self, report: Report) {
        self.job = None;
        self.content = None;
        if report.passed() {
            let e = self.e().clone();
            let solved = self.s.mark_solved(&e);
            let ch = self.c.chapter_of(&e);
            if matches!(solved, Solved::First(_))
                && self.s.solved_in(self.c.in_chapter(ch)) == ch.range.len()
            {
                self.party = Some(self.tick);
            }
            if solved != Solved::Again {
                self.solved = Some(solved);
                self.show(Pane::Result);
            }
        } else if self.c.touched(self.e()) != Some(false)
            && !matches!(report.outcome, Outcome::Cargo(_) | Outcome::Cancelled)
        {
            let id = self.e().id.clone();
            self.s.record(&id).attempts += 1;
        }
        self.report = Some(report);
        self.save();
    }

    fn edit(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let file = self.c.main_file(self.e());
        let Some(ed) = editor::find() else {
            self.message =
                "No editor found. Open the file yourself, or set RUSTLING_EDITOR to \"code\"."
                    .into();
            return Ok(());
        };
        let mut cmd = ed.command(&self.c.root.join(&file));
        let result = if ed.takes_over {
            ratatui::restore();
            let result = cmd.status().map(drop);
            *terminal = ratatui::try_init()?;
            terminal.clear()?;
            result
        } else {
            cmd.spawn().map(|mut child| {
                std::thread::spawn(move || child.wait());
            })
        };
        self.message = match result {
            Ok(()) if ed.takes_over => String::new(),
            Ok(()) => format!("Opened in {}.", ed.name()),
            Err(e) => format!("Can't start {}: {e}", ed.name()),
        };
        Ok(())
    }

    fn next(&mut self) {
        match self.s.next_unsolved(&self.c, Some(self.e())) {
            Some(e) => self.enter(e.number - 1),
            None => self.message = "Everything is solved. You finished the course!".into(),
        }
    }

    // --- keys --------------------------------------------------------------

    fn key(&mut self, k: KeyEvent) {
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
            self.quit = true;
        } else if self.party.take().is_some() || std::mem::take(&mut self.help) {
            // Any key closes these.
        } else if self.filtering {
            self.filter_key(k.code);
        } else if k.code == KeyCode::Char('?') {
            self.help = true;
        } else if self.working {
            self.work_key(k);
        } else {
            self.home_key(k.code);
        }
        self.cursor = self.cursor.min(self.visible().len().saturating_sub(1));
    }

    fn filter_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter => {
                self.filtering = false;
                if let ([only], false) = (&self.visible()[..], self.filter.is_empty()) {
                    self.enter(*only);
                }
            }
            KeyCode::Esc => self.focus(0),
            KeyCode::Up => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Down => self.cursor += 1,
            KeyCode::Backspace => {
                self.filter.pop();
                self.cursor = 0;
            }
            KeyCode::Char(c) => {
                self.filter.push(c);
                self.cursor = 0;
            }
            _ => {}
        }
    }

    fn home_key(&mut self, key: KeyCode) {
        self.message.clear();
        match key {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Esc => {
                let at = self.selected().unwrap_or(0);
                self.focus(at);
            }
            KeyCode::Up | KeyCode::Char('k') => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.cursor += 1,
            KeyCode::Right | KeyCode::Tab | KeyCode::PageDown | KeyCode::Char('l') => {
                self.jump(true)
            }
            KeyCode::Left | KeyCode::BackTab | KeyCode::PageUp | KeyCode::Char('h') => {
                self.jump(false)
            }
            KeyCode::Home | KeyCode::Char('g') => self.cursor = 0,
            KeyCode::End | KeyCode::Char('G') => self.cursor = usize::MAX,
            KeyCode::Char('/') => {
                self.focus(0);
                self.filtering = true;
            }
            KeyCode::Char('c') => self.enter(self.s.current_exercise(&self.c).number - 1),
            KeyCode::Char('n') => match self.s.next_unsolved(&self.c, None) {
                Some(e) => self.focus(e.number - 1),
                None => self.message = "Everything is solved. You finished the course!".into(),
            },
            KeyCode::Char('v') => {
                let all = self.due_only || self.s.due(&self.c).is_empty();
                if all && !self.due_only {
                    self.message = "Nothing to review today. Solved exercises come back after 3, 7, 21 and 60 days.".into();
                }
                self.focus(0);
                self.due_only = !all;
            }
            KeyCode::Char('e') => {
                if let Some(i) = self.selected() {
                    self.enter(i);
                    self.open_editor = true;
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(i) = self.selected() {
                    self.enter(i);
                }
            }
            _ => {}
        }
    }

    /// Goes to the first exercise of the next chapter, or of this or the previous one.
    fn jump(&mut self, forward: bool) {
        let all = self.visible();
        let chapter = |k: usize| self.c.exercises[all[k]].chapter;
        let starts: Vec<usize> =
            (0..all.len()).filter(|&k| k == 0 || chapter(k) != chapter(k - 1)).collect();
        let target = if forward {
            starts.iter().find(|&&k| k > self.cursor)
        } else {
            starts.iter().rfind(|&&k| k < self.cursor)
        };
        self.cursor = target.copied().unwrap_or(self.cursor);
    }

    fn work_key(&mut self, k: KeyEvent) {
        if let Some(question) = self.question.take() {
            if matches!(k.code, KeyCode::Char('y' | 'Y')) {
                self.answer_yes(question);
            }
            return;
        }
        self.message.clear();
        let id = self.e().id.clone();
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let toggle =
            |app: &mut App, pane| app.show(if app.pane == pane { Pane::Result } else { pane });
        match k.code {
            KeyCode::Char('d') if ctrl => self.scroll += 10,
            KeyCode::Char('u') if ctrl => self.scroll = self.scroll.saturating_sub(10),
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Esc if !matches!(self.pane, Pane::Result | Pane::Task) => {
                self.show(Pane::Result)
            }
            KeyCode::Esc | KeyCode::Char('m' | 'l') => self.working = false,
            KeyCode::Char('h') => {
                let all = self.e().hints.len();
                let r = self.s.record(&id);
                // Coming back to the hints shows the old ones first.
                if (self.pane == Pane::Hints || r.hints == 0) && r.hints < all {
                    r.hints += 1;
                    self.save();
                }
                self.show(Pane::Hints);
            }
            KeyCode::Char('s') if self.pane == Pane::Solution || self.s.may_see_solution(&id) => {
                toggle(self, Pane::Solution)
            }
            KeyCode::Char('s') => self.question = Some(Question::Solution),
            KeyCode::Char('d') if self.s.may_see_solution(&id) => toggle(self, Pane::Diff),
            KeyCode::Char('d') => {
                self.message = "Solve it first. Then d compares your code with ours.".into()
            }
            KeyCode::Char('v') => toggle(self, Pane::Raw),
            KeyCode::Char('t') => toggle(self, Pane::Task),
            KeyCode::Tab | KeyCode::BackTab => {
                let panes = self.panes();
                let at = panes.iter().position(|p| *p == self.pane).unwrap_or(0);
                let step = if k.code == KeyCode::Tab { 1 } else { panes.len() - 1 };
                self.show(panes[(at + step) % panes.len()]);
            }
            KeyCode::Char('r' | 'R') => self.question = Some(Question::Reset),
            KeyCode::Enter if self.passed() => self.next(),
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.show(Pane::Result);
                self.check();
            }
            KeyCode::Char('n') => self.next(),
            KeyCode::Right | KeyCode::Char(']') if self.ex + 1 < self.c.exercises.len() => {
                self.enter(self.ex + 1)
            }
            KeyCode::Left | KeyCode::Char('[' | 'p') if self.ex > 0 => self.enter(self.ex - 1),
            KeyCode::Char('e' | 'o') => self.open_editor = true,
            KeyCode::Down | KeyCode::Char('j') => self.scroll += 1,
            KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::PageDown => self.scroll += 10,
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
            KeyCode::Home | KeyCode::Char('g') => self.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => self.scroll = usize::MAX / 2,
            _ => {}
        }
    }

    fn answer_yes(&mut self, question: Question) {
        let e = self.e().clone();
        if question == Question::Solution {
            self.s.record(&e.id).peeked = true;
            self.save();
            self.show(Pane::Solution);
            return;
        }
        match self.c.reset(&e) {
            Ok(backup) => {
                self.s.start_over(&e.id);
                self.enter(self.ex);
                if let Some(dir) = backup {
                    self.message =
                        format!("Back to the start. Your version is in {}.", dir.display());
                }
            }
            Err(err) => self.message = format!("{err:#}"),
        }
    }

    fn passed(&self) -> bool {
        self.job.is_none() && self.report.as_ref().is_some_and(Report::passed)
    }

    /// The panes that Tab goes through.
    fn panes(&self) -> Vec<Pane> {
        let r = self.s.get(&self.e().id);
        let mut panes = vec![Pane::Task, Pane::Result];
        if r.is_some_and(|r| r.hints > 0) || self.pane == Pane::Hints {
            panes.push(Pane::Hints);
        }
        if self.s.may_see_solution(&self.e().id) {
            panes.extend([Pane::Solution, Pane::Diff]);
        }
        if self.pane == Pane::Raw {
            panes.push(Pane::Raw);
        }
        panes
    }

    /// Shows the result of a check that was made elsewhere, for a picture.
    pub fn pose(&mut self, exercise: usize, report: Report) {
        self.dry = true;
        self.enter(exercise);
        self.report = Some(report);
        self.show(Pane::Result);
    }

    // --- drawing -----------------------------------------------------------

    pub fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        if area.width < 50 || area.height < 14 {
            f.render_widget("Please make this window a little bigger.", area);
            return;
        }
        if self.working {
            self.draw_work(f, area);
        } else {
            self.draw_home(f, area);
        }
        if self.help {
            self.draw_help(f, area);
        }
        if let Some(start) = self.party {
            self.draw_party(f, area, self.tick - start);
        }
    }

    fn banner(&self, width: u16) -> Line<'static> {
        let mut l = ui::stats_line(&self.c, &self.s, if width < 100 { 12 } else { 24 });
        l.spans.insert(0, span(" rustling  ", Style::new().fg(theme().crab).bold()));
        l
    }

    fn draw_home(&self, f: &mut Frame, area: Rect) {
        let tall = area.height >= 30 && area.width >= 72;
        let beside = area.width >= 104;
        let top = match (tall, beside) {
            (true, true) => 7,
            (true, false) => 9,
            _ => 2,
        };
        let [head, body, foot] = areas(
            Layout::vertical([Constraint::Length(top), Constraint::Min(5), Constraint::Length(2)]),
            area,
        );
        if tall {
            f.render_widget(Paragraph::new(ui::banner()), pad(head, 1, 0));
            if beside {
                f.render_widget(
                    Paragraph::new(self.summary()),
                    Rect { x: 68, width: area.width - 69, ..head },
                );
            } else {
                f.render_widget(
                    ui::stats_line(&self.c, &self.s, 20),
                    Rect { x: 2, y: 7, height: 1, width: area.width - 2 },
                );
            }
        } else {
            f.render_widget(self.banner(area.width), Rect { height: 1, ..head });
        }

        let list = (body.width * 45 / 100).clamp(30, 50);
        let [left, right] =
            areas(Layout::horizontal([Constraint::Length(list), Constraint::Min(20)]), body);
        f.render_widget(Paragraph::new(self.map(left)), left);
        let block = frame().padding(Padding::horizontal(1));
        let inner = block.inner(right);
        f.render_widget(block, right);
        if let Some(i) = self.selected() {
            let lines = self.details(&self.c.exercises[i], usize::from(inner.width));
            let used = lines.len() as u16;
            f.render_widget(Paragraph::new(lines), inner);
            if inner.height >= used + 6 && inner.width > 20 {
                self.draw_ferris(
                    f,
                    Rect { x: inner.right() - 18, y: inner.bottom() - 5, width: 17, height: 5 },
                    Mood::Idle,
                );
            }
        }

        let mut keys = keys(
            area.width,
            &[
                ("c", "continue"),
                ("enter", "open"),
                ("n", "next unsolved"),
                ("/", "search"),
                ("←→", "chapter"),
                ("v", "reviews"),
            ],
        );
        if self.filtering || !self.filter.is_empty() {
            let cursor = if self.filtering { "█" } else { "" };
            keys = Line::from(vec![
                span(" Search: ", title()),
                span(format!("{}{cursor}", self.filter), plain()),
            ]);
            keys.spans.extend(pairs(&[("enter", "open"), ("esc", "show all")]));
        } else if self.due_only {
            keys = Line::from(span(" Due for review", title()));
            keys.spans
                .extend(pairs(&[("enter", "open, then r to start over"), ("esc", "show all")]));
        }
        f.render_widget(line(format!(" {}", self.message), warn()), Rect { height: 1, ..foot });
        f.render_widget(keys, Rect { y: foot.y + 1, height: 1, ..foot });
    }

    /// Next to the logo.
    fn summary(&self) -> Lines {
        let (done, all) = (self.s.solved_in(&self.c.exercises), self.c.exercises.len());
        let mut progress = ui::bar(done, all, 22);
        progress.push(Span::raw(format!(" {done}/{all}")));
        let mut numbers = vec![span(format!("{} XP", self.s.xp()), warn().bold())];
        if let n @ 1.. = self.s.streak() {
            numbers.push(span(format!("   {n}-day streak"), good()));
        }
        let mut out = vec![
            Line::default(),
            line(state::rank(done, all), title()),
            Line::from(progress),
            Line::from(numbers),
        ];
        if let Some((rank, missing)) = state::next_rank(done, all) {
            out.push(line(format!("{missing} more to {rank}"), dim()));
        }
        if let n @ 1.. = self.s.due(&self.c).len() {
            out.push(line(format!("↻ {n} to review (v)"), warn()));
        }
        out
    }

    /// All chapters, with the exercises of the selected one.
    fn map(&self, area: Rect) -> Lines {
        let shown = self.visible();
        if shown.is_empty() {
            return vec![
                Line::default(),
                line(format!("  Nothing matches \"{}\".", self.filter), dim()),
            ];
        }
        let current = self.s.current_exercise(&self.c);
        let selected = self.selected();
        let filtered = self.due_only || !self.filter.is_empty();
        let bar = if area.width < 40 { 5 } else { 8 };
        let name_width = usize::from(area.width) - bar - 9;
        let (mut out, mut at, mut part) = (vec![], 0, "");
        for (k, ch) in self.c.chapters.iter().enumerate() {
            let list: Vec<usize> = shown.iter().copied().filter(|i| ch.range.contains(i)).collect();
            if list.is_empty() {
                continue;
            }
            if ch.part != part {
                part = &ch.part;
                out.push(line(format!(" {}", part.to_uppercase()), dim()));
            }
            let open = filtered || selected.is_some_and(|i| ch.range.contains(&i));
            let done = self.s.solved_in(self.c.in_chapter(ch));
            let style = if open {
                title()
            } else if done == ch.range.len() {
                good()
            } else {
                plain()
            };
            let name = clip(&format!("{:>2} {}", k + 1, ch.title), name_width);
            let mut l = vec![span(format!(" {name:<name_width$} "), style)];
            l.extend(ui::bar(done, ch.range.len(), bar));
            l.push(span(format!(" {done}/{}", ch.range.len()), dim()));
            out.push(Line::from(l));
            for i in list.into_iter().filter(|_| open) {
                let e = &self.c.exercises[i];
                let text = clip(&e.title, usize::from(area.width) - 9);
                let mut l = Line::from(vec![Span::raw("    "), ui::mark(&self.s, e, current)]);
                if Some(i) == selected {
                    at = out.len();
                    l.push_span(span(format!(" {text} "), title().reversed()));
                } else {
                    l.push_span(Span::raw(format!(" {text}")));
                }
                out.push(l);
            }
        }
        let height = usize::from(area.height);
        let first = at.saturating_sub(height / 2).min(out.len().saturating_sub(height));
        out.split_off(first)
    }

    fn details(&self, e: &Exercise, width: usize) -> Lines {
        let mut about = vec![span(e.kind.clone(), bold()), Span::raw("   ")];
        about.extend(ui::level(e.level));
        about.push(span(format!("   {} XP", self.s.reward(e)), warn()));
        let mut out = vec![
            line(e.title.clone(), title()),
            Line::from(about),
            Line::default(),
            line("You'll practise", bold()),
        ];
        for c in &e.concepts {
            out.push(Line::from(vec![span("  • ", accent()), Span::raw(c.clone())]));
        }
        out.extend([Line::default(), line("File", bold())]);
        out.extend(ui::wrap(
            line(format!("  {}", self.c.main_file(e)), accent()),
            width,
            vec![Span::raw("  ")],
        ));
        out.push(Line::default());
        if let Some(r) = self.s.get(&e.id) {
            let status = match r.solved_at {
                Some(_) if r.reviewing => Some(("↻ Practising again".to_string(), warn())),
                Some(_) if self.s.is_due(&e.id) => Some(("↻ Due for review".to_string(), warn())),
                Some(at) => {
                    Some((format!("✓ Solved on {} for {} XP", state::date(at), r.xp), good()))
                }
                None if r.attempts > 0 => Some((
                    format!("◐ Started, {}", ui::count(r.attempts as usize, "attempt")),
                    warn(),
                )),
                None => None,
            };
            if let Some((text, style)) = status {
                out.extend([line(text, style), Line::default()]);
            }
        }
        let ch = self.c.chapter_of(e);
        out.push(line(format!("About \"{}\"", ch.title), bold()));
        out.extend(ui::prose(&ch.summary, width));
        out
    }

    fn mood(&self) -> Mood {
        match &self.report {
            _ if self.job.is_some() => Mood::Working,
            _ if self.pane == Pane::Hints => Mood::Thinking,
            Some(r) if r.passed() => Mood::Happy,
            Some(_) if self.pane != Pane::Task => Mood::Sad,
            _ => Mood::Idle,
        }
    }

    fn draw_ferris(&self, f: &mut Frame, area: Rect, mood: Mood) {
        let mut art = ferris(mood);
        let step = self.tick / 3 % 2;
        match mood {
            // Scuttles from side to side while Cargo works.
            Mood::Working if step == 1 => art = art.map(|l| format!(" {l}")),
            Mood::Idle if self.blinks() && self.tick > 2 => art[2] = art[2].replace('o', "-"),
            _ => {}
        }
        let style = Style::new().fg(theme().crab).bold();
        let lines: Lines = art.into_iter().map(|l| line(l, style)).collect();
        f.render_widget(Paragraph::new(lines), area);
    }

    fn draw_work(&mut self, f: &mut Frame, area: Rect) {
        let art = area.height >= 22 && area.width >= 72;
        let [top, head, body, foot] = areas(
            Layout::vertical([
                Constraint::Length(if area.height >= 28 { 2 } else { 1 }),
                Constraint::Length(if art { 5 } else { 3 }),
                Constraint::Min(4),
                Constraint::Length(2),
            ]),
            area,
        );
        f.render_widget(self.banner(area.width), Rect { height: 1, ..top });

        let mut lines = ui::header(&self.c, self.e());
        lines.push(Line::from(vec![
            span("Edit ", dim()),
            span(self.c.main_file(self.e()), accent()),
        ]));
        if art {
            lines.insert(0, Line::default());
        }
        let left = pad(head, 1, 0);
        f.render_widget(
            Paragraph::new(lines),
            Rect { width: left.width.saturating_sub(if art { 20 } else { 0 }), ..left },
        );
        if art {
            self.draw_ferris(
                f,
                Rect { x: head.right() - 20, y: head.y, width: 19, height: 5 },
                self.mood(),
            );
        }

        // The pane, with its tabs in the frame.
        let mut tabs = vec![Span::raw(" ")];
        for p in self.panes() {
            let r = self.s.get(&self.e().id);
            let name = match p {
                Pane::Task => "Task".to_string(),
                Pane::Result => "Result".to_string(),
                Pane::Hints => {
                    format!("Hints {}/{}", r.map_or(0, |r| r.hints), self.e().hints.len())
                }
                Pane::Solution => "Solution".to_string(),
                Pane::Diff => "Yours against ours".to_string(),
                Pane::Raw => "Raw output".to_string(),
            };
            let style = if p == self.pane { title().reversed() } else { dim() };
            tabs.extend([span(format!(" {name} "), style), Span::raw(" ")]);
        }
        let block = frame().title(Line::from(tabs)).padding(Padding::horizontal(1));
        let inner = block.inner(body);
        let width = usize::from(inner.width).min(110);
        if self.content.as_ref().is_none_or(|(w, _)| *w != width) {
            self.content = Some((width, self.pane_lines(width)));
        }
        let (_, lines) = self.content.as_ref().expect("just made");
        let height = usize::from(inner.height);
        let hidden = lines.len().saturating_sub(height);
        self.scroll = self.scroll.min(hidden);
        let block = if hidden > 0 {
            let percent = (self.scroll + height) * 100 / lines.len();
            block.title_bottom(line(format!(" ↑↓ {percent}% "), dim()).alignment(Alignment::Right))
        } else {
            block
        };
        let shown: Lines = lines.iter().skip(self.scroll).take(height).cloned().collect();
        f.render_widget(block, body);
        f.render_widget(Paragraph::new(shown), inner);

        let (status, keys) = self.footer(area.width);
        f.render_widget(status, Rect { height: 1, ..foot });
        f.render_widget(keys, Rect { y: foot.y + 1, height: 1, ..foot });
    }

    fn footer(&self, width: u16) -> (Line<'static>, Line<'static>) {
        let id = &self.e().id;
        if let Some(q) = self.question {
            let (text, yes, no) = match q {
                Question::Solution => (
                    " Show the solution? It halves the XP, and a hint may be enough.",
                    "show it",
                    "keep trying",
                ),
                Question::Reset if self.s.solved(id) => (
                    " Practise it again from the start? You keep your XP and a backup.",
                    "start over",
                    "cancel",
                ),
                Question::Reset => {
                    (" Start this exercise over? A backup is kept.", "start over", "cancel")
                }
            };
            let mut keys = Line::default();
            keys.spans.extend(pairs(&[("y", yes), ("any other key", no)]));
            return (line(text, warn().bold()), keys);
        }
        let status = if let Some(job) = &self.job {
            let live = job.live.lock().expect("no panic while locked").clone();
            let live = clip(&live, usize::from(width).saturating_sub(16));
            Line::from(vec![
                span(format!(" {} Checking  ", ui::SPINNER[self.tick % 10]), title()),
                span(live, dim()),
            ])
        } else if !self.message.is_empty() {
            line(format!(" {}", self.message), warn())
        } else if self.passed() {
            line(" Solved. Press n for the next one.", good().bold())
        } else if self.s.is_due(id) {
            line(" Due for review. Press r to solve it again from the start.", warn())
        } else if self.pane == Pane::Task && self.report.is_some() {
            line(" Edit the file and save it to check. Tab shows what is wrong now.", dim())
        } else {
            line(" Watching. Save the file to check it.", dim())
        };
        let solved = self.s.may_see_solution(id);
        let keys = if self.passed() {
            keys(
                width,
                &[
                    ("n", "next"),
                    ("d", "compare with ours"),
                    ("l", "list"),
                    ("r", "start over"),
                    ("e", "edit"),
                    ("v", "raw"),
                ],
            )
        } else {
            let last = if solved { ("d", "compare") } else { ("s", "solution") };
            keys(
                width,
                &[
                    ("h", "hint"),
                    ("e", "edit"),
                    ("n", "next"),
                    last,
                    ("l", "list"),
                    ("tab", "switch"),
                    ("r", "reset"),
                    ("v", "raw"),
                    ("space", "check"),
                ],
            )
        };
        (status, keys)
    }

    fn pane_lines(&self, width: usize) -> Lines {
        let e = self.e();
        match self.pane {
            Pane::Task => {
                ui::task(&self.c, e).into_iter().flat_map(|l| ui::wrap(l, width, vec![])).collect()
            }
            Pane::Hints => {
                let shown = self.s.get(&e.id).map_or(0, |r| r.hints);
                let mut out = ui::hints(e, shown, width);
                let text = match e.hints.len() - shown {
                    0 => "That was the last hint. s shows our solution.".to_string(),
                    n => format!("Press h for the next hint ({n} left)."),
                };
                out.extend([Line::default(), line(text, dim())]);
                out
            }
            Pane::Solution => ui::solution(&self.c, e)
                .into_iter()
                .flat_map(|l| ui::wrap(l, width, vec![Span::raw("      ")]))
                .collect(),
            Pane::Diff => ui::comparison(&self.c, e)
                .into_iter()
                .flat_map(|l| ui::wrap(l, width, vec![Span::raw("      ")]))
                .collect(),
            Pane::Raw => {
                let raw = self.report.as_ref().map_or("Nothing yet.", |r| r.raw.trim_end());
                raw.lines()
                    .flat_map(|l| {
                        ui::wrap(
                            line(l.replace('\t', "    "), plain()),
                            width,
                            vec![Span::raw("  ")],
                        )
                    })
                    .collect()
            }
            Pane::Result => match &self.report {
                Some(r) => self.result(r, width),
                None => ui::prose(
                    "Checking for the first time. Crates that this exercise needs may have to be downloaded and compiled, which can take a minute. Later checks are quick.",
                    width,
                ),
            },
        }
    }

    fn result(&self, r: &Report, width: usize) -> Lines {
        let e = self.e();
        let mut out = ui::result(&self.c, e, r, width);
        if !r.passed() {
            return out;
        }
        out.push(Line::default());
        let ch = self.c.chapter_of(e);
        let done = self.s.solved_in(self.c.in_chapter(ch));
        let mut l = vec![span(format!("{}  ", ch.title), bold())];
        l.extend(ui::bar(done, ch.range.len(), 20));
        l.push(Span::raw(format!(" {done}/{}", ch.range.len())));
        match self.solved {
            Some(Solved::First(xp)) => l.push(span(format!("   +{xp} XP"), warn().bold())),
            Some(Solved::Review) => {
                l.push(span("   Reviewed! It comes back after a longer break.", good()))
            }
            _ => {}
        }
        out.push(Line::from(l));
        if let Some(next) = self.s.next_unsolved(&self.c, Some(e)) {
            out.push(Line::from(vec![span("Next up  ", dim()), Span::raw(next.title.clone())]));
        }
        out
    }

    fn draw_help(&self, f: &mut Frame, area: Rect) {
        let home = [
            ("↑↓  j k", "move"),
            ("←→  tab", "previous or next chapter"),
            ("enter", "open the exercise"),
            ("c", "continue where you were"),
            ("n", "go to the next unsolved exercise"),
            ("/", "search by name, topic or kind"),
            ("v", "show what is due for review"),
            ("e", "open it in your editor"),
            ("q", "quit, your progress is saved"),
        ];
        let work = [
            ("h", "show the next hint, for free"),
            ("n", "next unsolved exercise"),
            ("[ ]", "previous or next exercise"),
            ("e", "open the file in your editor"),
            ("space", "check again"),
            ("t  v  tab", "task, raw output, next tab"),
            ("s", "our solution"),
            ("d", "compare your code with ours"),
            ("r", "start over, with a backup"),
            ("l  esc", "back to the list"),
            ("q", "quit, your progress is saved"),
        ];
        let rows: &[(&str, &str)] = if self.working { &work } else { &home };
        let row = |(k, what): &(&str, &str)| {
            Line::from(vec![span(format!("{k:<11}"), title()), Span::raw(what.to_string())])
        };
        let mut lines: Lines = rows.iter().map(row).collect();
        let marks = "✓ solved  ▶ current  ◐ started  ↻ review";
        if !self.working {
            lines.extend([Line::default(), line(marks, dim())]);
        }
        popup(f, area, "Keys", lines);
    }

    fn draw_party(&self, f: &mut Frame, area: Rect, age: usize) {
        let colours = [theme().crab, theme().warn, theme().good, theme().info, theme().code];
        let buf = f.buffer_mut();
        // Numbers that look random, but fall steadily from frame to frame.
        for i in 0..usize::from(area.width) * usize::from(area.height) / 30 {
            let seed = i.wrapping_mul(2_654_435_761) >> 7;
            let x = (seed % usize::from(area.width) + (age / 4 + i) % 3) % usize::from(area.width);
            let y = seed / 311 % 97 + age * (1 + i % 3) / 3;
            let y = y % usize::from(area.height);
            let x = area.x + x as u16;
            let y = area.y + y as u16;
            // Not between words, only in empty space.
            let empty = |x: u16| x >= area.right() || buf[(x, y)].symbol() == " ";
            if empty(x.saturating_sub(1)) && empty(x) && empty(x + 1) {
                let cell = &mut buf[(x, y)];

                cell.set_symbol(["*", "+", "•", "o", "'"][i % 5])
                    .set_fg(colours[i % colours.len()]);
            }
        }
        let ch = self.c.chapter_of(self.e());
        let list = self.c.in_chapter(ch);
        let xp: u32 = list.iter().filter_map(|e| self.s.get(&e.id)).map(|r| r.xp).sum();
        let hop = ferris(if (age / 4).is_multiple_of(2) { Mood::Happy } else { Mood::Idle });
        let mut lines: Lines = hop
            .into_iter()
            .map(|l| line(l, Style::new().fg(theme().crab).bold()).centered())
            .collect();
        lines.push(Line::default());
        let finished = self.s.next_unsolved(&self.c, None).is_none();
        let text =
            if finished { "You finished the whole course!".to_string() } else { ch.title.clone() };
        lines.push(line(text, title()).centered());
        lines.push(
            line(format!("{}, {xp} XP", ui::count(list.len(), "exercise")), plain()).centered(),
        );
        lines.extend([Line::default(), line("Press any key", dim()).centered()]);
        popup(f, area, "Chapter complete", lines);
    }
}

fn areas<const N: usize>(layout: Layout, area: Rect) -> [Rect; N] {
    layout.areas(area)
}

fn pad(r: Rect, x: u16, y: u16) -> Rect {
    Rect {
        x: r.x + x,
        y: r.y + y,
        width: r.width.saturating_sub(2 * x),
        height: r.height.saturating_sub(2 * y),
    }
}

fn frame() -> Block<'static> {
    Block::bordered().border_type(BorderType::Rounded).border_style(dim())
}

fn popup(f: &mut Frame, area: Rect, name: &str, lines: Lines) {
    let width =
        (lines.iter().map(Line::width).max().unwrap_or(0) as u16 + 8).max(36).min(area.width);
    let height = (lines.len() as u16 + 4).min(area.height);
    let r = Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    };
    let block = frame()
        .border_style(accent())
        .title(line(format!(" {name} "), title()))
        .padding(Padding::symmetric(3, 1));
    f.render_widget(Clear, r);
    f.render_widget(Paragraph::new(lines).block(block), r);
}

fn clip(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    text.chars().take(width.saturating_sub(1)).chain(['…']).collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<Span<'static>> {
    list.iter()
        .flat_map(|(k, what)| [span(format!(" {k}"), title()), span(format!(" {what} "), dim())])
        .collect()
}

/// As many keys as fit, and always the way to the others.
fn keys(width: u16, list: &[(&str, &str)]) -> Line<'static> {
    let last = pairs(&[("?", "help"), ("q", "quit")]);
    let mut left = usize::from(width) - last.iter().map(Span::width).sum::<usize>();
    let mut spans = vec![];
    for item in list {
        let new = pairs(&[*item]);
        let w: usize = new.iter().map(Span::width).sum();
        if w > left {
            break;
        }
        left -= w;
        spans.extend(new);
    }
    spans.extend(last);
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::Diagnostic;
    use crate::course::tests::demo;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn app() -> App {
        let mut s = State::default();
        s.clock = Some(1_000_000);
        App { dry: true, ..App::new(demo(), s) }
    }

    fn press(app: &mut App, keys: &str) {
        for c in keys.chars() {
            let code = match c {
                '\n' => KeyCode::Enter,
                '\x1b' => KeyCode::Esc,
                c => KeyCode::Char(c),
            };
            app.key(KeyEvent::new(code, KeyModifiers::NONE));
        }
    }

    fn screen(app: &mut App, w: u16, h: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal.draw(|f| app.draw(f)).unwrap();
        let buf = terminal.backend().buffer().clone();
        let row = |y| (0..w).map(|x| buf[(x, y)].symbol()).collect::<String>();
        (0..h).map(|y| row(y).trim_end().to_string() + "\n").collect()
    }

    fn report(outcome: Outcome) -> Report {
        Report {
            outcome,
            warnings: vec![],
            stdout: String::new(),
            tests_passed: 3,
            took: Duration::ZERO,
            raw: "raw text".into(),
        }
    }

    fn broken() -> Report {
        let d = Diagnostic {
            error: true,
            code: "E0382".into(),
            message: "use of moved value: `v`".into(),
            ansi: "error[E0382]: use of moved value: `v`".into(),
            ..Diagnostic::default()
        };
        report(Outcome::Build(vec![d]))
    }

    const SMALL: (u16, u16) = (80, 24);
    const LARGE: (u16, u16) = (140, 45);

    fn has(text: &str, parts: &[&str]) {
        for p in parts {
            assert!(text.contains(p), "{p:?} is missing in\n{text}");
        }
    }

    #[test]
    fn home_fits_small_and_large_windows() {
        let mut app = app();
        let small = screen(&mut app, SMALL.0, SMALL.1);
        has(
            &small,
            &[
                "rustling",
                "0/3",
                "FOUNDATIONS",
                "1 Basics",
                "2 Async with Tokio",
                "Title of hello",
                "You'll practise",
                "? help",
                "q quit",
            ],
        );
        assert!(!small.contains("|___/"), "no room for the logo");
        has(
            &screen(&mut app, LARGE.0, LARGE.1),
            &["|___/", "Curious Crab", "1 more to", "( o   o )"],
        );
        has(&screen(&mut app, 40, 10), &["bigger"]);
        press(&mut app, "?");
        has(&screen(&mut app, SMALL.0, SMALL.1), &["Keys", "continue where you were"]);
    }

    #[test]
    fn work_shows_the_error_the_tip_and_the_crab() {
        let mut app = app();
        press(&mut app, "\n");
        app.report = Some(broken());
        app.show(Pane::Result);
        for (w, h) in [SMALL, LARGE] {
            let text = screen(&mut app, w, h);
            has(
                &text,
                &[
                    "Title of hello",
                    "exercises/01_basics/hello/hello.rs",
                    "Doesn't compile yet: 1 error",
                    "In plain English",
                    "x   x",
                    "h hint",
                    "q quit",
                ],
            );
        }
        assert!(!screen(&mut app, 80, 18).contains("x   x"), "no room for the crab");
    }

    #[test]
    fn hints_and_solution() {
        let mut app = app();
        press(&mut app, "\nh");
        has(&screen(&mut app, SMALL.0, SMALL.1), &["Hints 1/2", "First hint", "o   O"]);
        press(&mut app, "\x1bh");
        assert_eq!(app.s.get("hello").unwrap().hints, 1, "coming back shows no new hint");
        press(&mut app, "h");
        has(&screen(&mut app, SMALL.0, SMALL.1), &["Second hint", "last hint"]);
        press(&mut app, "s");
        has(&screen(&mut app, SMALL.0, SMALL.1), &["halves the XP"]);
        press(&mut app, "x");
        assert!(!app.s.may_see_solution("hello"));
        press(&mut app, "sy");
        assert!(app.pane == Pane::Solution && app.s.may_see_solution("hello"));
    }

    #[test]
    fn solving_moves_on_and_finishing_a_chapter_is_celebrated() {
        let mut app = app();
        press(&mut app, "c");
        app.finish(broken());
        assert_eq!(app.s.get("hello").unwrap().attempts, 1);
        app.finish(report(Outcome::Passed));
        has(&screen(&mut app, SMALL.0, SMALL.1), &["Solved!", "+10 XP", "1/2", "^   ^", "Press n"]);
        assert!(app.party.is_none());
        press(&mut app, "n");
        assert_eq!(app.e().id, "moves");
        app.finish(report(Outcome::Passed));
        app.tick += 5;
        for (w, h) in [SMALL, LARGE] {
            has(&screen(&mut app, w, h), &["Chapter complete", "2 exercises, 30 XP"]);
        }
        press(&mut app, "x");
        assert!(app.party.is_none() && app.working);
        press(&mut app, "\n");
        assert_eq!(app.e().id, "tasks");
    }

    #[test]
    fn searching_and_jumping() {
        let mut app = app();
        app.key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
        assert_eq!(app.selected(), Some(2));
        app.key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
        assert_eq!(app.selected(), Some(0));
        press(&mut app, "/zzz");
        assert_eq!(app.selected(), None);
        has(&screen(&mut app, SMALL.0, SMALL.1), &["Nothing matches", "Search: zzz"]);
        press(&mut app, "\x1b/tokio\n");
        assert_eq!((app.working, app.e().id.as_str()), (true, "tasks"));
        press(&mut app, "l");
        assert!(!app.working);
        press(&mut app, "q");
        assert!(app.quit);
    }

    #[test]
    fn reviews_are_listed() {
        let mut app = app();
        press(&mut app, "v");
        has(&screen(&mut app, SMALL.0, SMALL.1), &["Nothing to review today"]);
        let e = app.c.exercises[1].clone();
        app.s.mark_solved(&e);
        app.s.clock = Some(1_000_000 + 3 * 86_400);
        press(&mut app, "v");
        assert_eq!(app.visible(), [1]);
        has(&screen(&mut app, SMALL.0, SMALL.1), &["Due for review", "↻"]);
    }
}
