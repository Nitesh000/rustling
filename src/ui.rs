//! Draws results, hints and lists as styled lines. The commands print them and
//! the dashboard puts them on the screen, so both look the same.

use std::io::{IsTerminal, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthChar;

use crate::check::{Diagnostic, Failure, Outcome, Report};
use crate::course::{Course, Exercise, Mode};
use crate::diff;
use crate::explain::{self, Tip};
use crate::logo;
use crate::state::{self, State};

pub type Lines = Vec<Line<'static>>;

// --- colours ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Background {
    Dark,
    Light,
    Unknown,
}

pub struct Theme {
    pub crab: Color,
    /// Both ends of the lettering's gradient.
    ink: [(u8, u8, u8); 2],
    pub accent: Color,
    pub good: Color,
    pub bad: Color,
    pub warn: Color,
    pub info: Color,
    pub dim: Color,
    pub code: Color,
    truecolor: bool,
}

impl Theme {
    fn new(background: Background, truecolor: bool) -> Theme {
        let c = |hex: u32| rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, truecolor);
        match background {
            Background::Dark => Theme {
                crab: c(0xF4622A),
                ink: [(255, 106, 43), (255, 200, 112)],
                accent: c(0xFF9A57),
                good: c(0x8BD47E),
                bad: c(0xFF7B72),
                warn: c(0xF2CC60),
                info: c(0x79B8FF),
                dim: c(0x978F87),
                code: c(0x7CCBC3),
                truecolor,
            },
            Background::Light => Theme {
                crab: c(0xD9480F),
                ink: [(176, 52, 4), (222, 130, 20)],
                accent: c(0xB8430A),
                good: c(0x1A7F37),
                bad: c(0xCF222E),
                warn: c(0x8A5A00),
                info: c(0x0550AE),
                dim: c(0x6B6560),
                code: c(0x0F6E6A),
                truecolor,
            },
            // Middle tones, which can be read on both.
            Background::Unknown => Theme {
                crab: c(0xE8591A),
                ink: [(216, 72, 15), (236, 150, 44)],
                accent: c(0xDB651D),
                good: c(0x2F9E50),
                bad: c(0xE04A3F),
                warn: c(0xB9820F),
                info: c(0x3B82D6),
                dim: c(0x85807B),
                code: c(0x1C948C),
                truecolor,
            },
        }
    }
}

impl Theme {
    /// For `NO_COLOR`: bold and reversed text still show what matters.
    fn colourless() -> Theme {
        let c = Color::Reset;
        let ink = [(0, 0, 0); 2];
        Theme {
            crab: c,
            ink,
            accent: c,
            good: c,
            bad: c,
            warn: c,
            info: c,
            dim: c,
            code: c,
            truecolor: false,
        }
    }
}

static THEME: OnceLock<Theme> = OnceLock::new();

pub fn theme() -> &'static Theme {
    THEME.get_or_init(|| {
        if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
            return Theme::colourless();
        }
        let var = |name| std::env::var(name).unwrap_or_default();
        let background = match var("RUSTLING_THEME").as_str() {
            "dark" => Background::Dark,
            "light" => Background::Light,
            _ => match var("COLORFGBG").rsplit(';').next().and_then(|n| n.parse::<u8>().ok()) {
                Some(7 | 9..=15) => Background::Light,
                Some(_) => Background::Dark,
                None => Background::Unknown,
            },
        };
        let truecolor = matches!(var("COLORTERM").as_str(), "truecolor" | "24bit")
            || std::env::var_os("WT_SESSION").is_some();
        Theme::new(background, truecolor)
    })
}

/// Dark colours, whatever the terminal says. For pictures.
pub fn force_dark() {
    FORCE.store(true, Ordering::Relaxed);
    let _ = THEME.set(Theme::new(Background::Dark, true));
}

/// Terminals without 24-bit colour get the closest of the 256 standard ones.
fn rgb(r: u8, g: u8, b: u8, truecolor: bool) -> Color {
    if truecolor {
        return Color::Rgb(r, g, b);
    }
    let level = |v: u8| {
        if v < 48 {
            0
        } else if v < 115 {
            1
        } else {
            (v - 35) / 40
        }
    };
    if r.abs_diff(g) < 12 && g.abs_diff(b) < 12 && (8..238).contains(&r) {
        return Color::Indexed(232 + (r - 8) / 10);
    }
    Color::Indexed(16 + 36 * level(r) + 6 * level(g) + level(b))
}

pub fn accent() -> Style {
    Style::new().fg(theme().accent)
}
pub fn title() -> Style {
    accent().bold()
}
pub fn good() -> Style {
    Style::new().fg(theme().good)
}
pub fn bad() -> Style {
    Style::new().fg(theme().bad)
}
pub fn warn() -> Style {
    Style::new().fg(theme().warn)
}
pub fn dim() -> Style {
    Style::new().fg(theme().dim)
}
pub fn code() -> Style {
    Style::new().fg(theme().code)
}
pub fn plain() -> Style {
    Style::new()
}
pub fn bold() -> Style {
    Style::new().bold()
}

pub fn span(text: impl Into<String>, style: Style) -> Span<'static> {
    Span::styled(text.into(), style)
}

pub fn line(text: impl Into<String>, style: Style) -> Line<'static> {
    Line::from(span(text, style))
}

/// Some text with `code` between backticks in another colour. Without colours
/// the backticks stay.
pub fn rich(text: &str, style: Style) -> Vec<Span<'static>> {
    if !colours() {
        return vec![span(text, style)];
    }
    let parts = text.split('`').enumerate();
    parts
        .filter(|(_, p)| !p.is_empty())
        .map(|(i, p)| span(p, if i % 2 == 1 { code() } else { style }))
        .collect()
}

// --- printing --------------------------------------------------------------

static FORCE: AtomicBool = AtomicBool::new(false);

/// Whether we may print colours.
fn colours() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    FORCE.load(Ordering::Relaxed)
        || *ON.get_or_init(|| {
            let set = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty() && v != "0");
            if set("NO_COLOR") {
                return false;
            }
            if set("CLICOLOR_FORCE") || set("FORCE_COLOR") {
                return true;
            }
            #[cfg(windows)]
            if !ratatui::crossterm::ansi_support::supports_ansi() {
                return false;
            }
            std::io::stdout().is_terminal() && std::env::var("TERM").as_deref() != Ok("dumb")
        })
}

pub fn print(lines: &[Line]) {
    let mut out = String::new();
    for l in lines {
        for s in &l.spans {
            out.push_str(&if colours() { to_ansi(s, l.style) } else { s.content.to_string() });
        }
        out.truncate(out.trim_end_matches(' ').len());
        out.push('\n');
    }
    // `rustling list | head` closes the pipe early, which is fine.
    if std::io::stdout().write_all(out.as_bytes()).is_err() {
        std::process::exit(0);
    }
}

pub fn say(text: &str) {
    print(&text.lines().map(|l| Line::from(rich(l, plain()))).collect::<Vec<_>>());
}

fn to_ansi(s: &Span, base: Style) -> String {
    let style = base.patch(s.style);
    let mut codes = vec![];
    for (m, n) in [
        (Modifier::BOLD, "1"),
        (Modifier::DIM, "2"),
        (Modifier::ITALIC, "3"),
        (Modifier::UNDERLINED, "4"),
        (Modifier::REVERSED, "7"),
    ] {
        if style.add_modifier.contains(m) {
            codes.push(n.to_string());
        }
    }
    match style.fg {
        Some(Color::Rgb(r, g, b)) => codes.push(format!("38;2;{r};{g};{b}")),
        Some(Color::Indexed(n)) => codes.push(format!("38;5;{n}")),
        _ => {}
    }
    if codes.is_empty() {
        s.content.to_string()
    } else {
        format!("\x1b[{}m{}\x1b[0m", codes.join(";"), s.content)
    }
}

/// The columns to use for output on this terminal.
pub fn width() -> usize {
    let size = ratatui::crossterm::terminal::size().map_or(0, |(w, _)| usize::from(w));
    if std::io::stdout().is_terminal() && size > 0 { size.clamp(40, 100) } else { 100 }
}

/// How to type a command: `cargo run -- check x`, or `rustling check x` when installed.
pub fn cmd(args: &str) -> String {
    static CARGO: OnceLock<bool> = OnceLock::new();
    let by_cargo = *CARGO.get_or_init(|| {
        let exe = std::env::current_exe().unwrap_or_default();
        let folder = exe.parent().and_then(Path::file_name).unwrap_or_default();
        std::env::var("CARGO_PKG_NAME").as_deref() == Ok("rustling")
            || folder == "debug"
            || folder == "release"
    });
    match (by_cargo, args) {
        (true, "") => "cargo run".to_string(),
        (true, _) => format!("cargo run -- {args}"),
        (false, "") => "rustling".to_string(),
        (false, _) => format!("rustling {args}"),
    }
}

// --- wrapping --------------------------------------------------------------

/// Breaks a styled line at spaces. What follows starts with `indent`.
pub fn wrap(l: Line<'static>, width: usize, indent: Vec<Span<'static>>) -> Lines {
    let width = width.max(10);
    if l.width() <= width {
        return vec![l];
    }
    let pad: usize = indent.iter().map(Span::width).sum();
    let chars: Vec<(char, Style)> =
        l.spans.iter().flat_map(|s| s.content.chars().map(|c| (c, s.style))).collect();
    let mut out = vec![];
    let mut start = 0;
    while start < chars.len() {
        let room = if out.is_empty() { width } else { width.saturating_sub(pad).max(5) };
        let (mut end, mut used, mut space) = (start, 0, None);
        while end < chars.len() {
            let w = chars[end].0.width().unwrap_or(0);
            if used + w > room {
                break;
            }
            // A break only counts after some text, not inside the indentation.
            if chars[end].0 == ' ' && used > room / 3 {
                space = Some(end);
            }
            used += w;
            end += 1;
        }
        let stop = if end == chars.len() || chars[end].0 == ' ' {
            end
        } else {
            space.unwrap_or(end.max(start + 1))
        };
        let mut spans = if out.is_empty() { vec![] } else { indent.clone() };
        for (c, style) in &chars[start..stop] {
            match spans.last_mut() {
                Some(s) if s.style == *style => s.content.to_mut().push(*c),
                _ => spans.push(span(c.to_string(), *style)),
            }
        }
        out.push(Line::from(spans));
        start = stop;
        while start < chars.len() && chars[start].0 == ' ' {
            start += 1;
        }
    }
    out
}

/// Wrapped text with highlighted `code`.
pub fn prose(text: &str, width: usize) -> Lines {
    text.lines().flat_map(|l| wrap(Line::from(rich(l, plain())), width, vec![])).collect()
}

/// Puts something in front of the first line, and as much space before the rest.
fn bullet(mark: Span<'static>, lines: Lines) -> Lines {
    let pad = " ".repeat(mark.width());
    let each = lines.into_iter().enumerate();
    each.map(|(i, mut l)| {
        l.spans.insert(0, if i == 0 { mark.clone() } else { Span::raw(pad.clone()) });
        l
    })
    .collect()
}

/// A frame with a title.
fn boxed(name: &str, lines: Lines, width: usize) -> Lines {
    let inner = width.saturating_sub(4);
    let edge = dim();
    let rule = (inner + 1).saturating_sub(name.chars().count() + 2);
    let mut out = vec![Line::from(vec![
        span("╭─ ", edge),
        span(name, title()),
        span(format!(" {}╮", "─".repeat(rule)), edge),
    ])];
    for mut l in lines {
        let fill = inner.saturating_sub(l.width());
        l.spans.insert(0, span("│ ", edge));
        l.spans.push(span(format!("{} │", " ".repeat(fill)), edge));
        out.push(l);
    }
    out.push(line(format!("╰{}╯", "─".repeat(inner + 2)), edge));
    out
}

/// Turns the colours that rustc prints into ours, which suit the background.
fn from_ansi(text: &str) -> Lines {
    let (mut out, mut spans, mut style) = (vec![], vec![], plain());
    let mut rest = text;
    while !rest.is_empty() {
        let at = rest.find(['\x1b', '\n']).unwrap_or(rest.len());
        if at > 0 {
            spans.push(span(rest[..at].trim_end_matches('\r').replace('\t', "    "), style));
        }
        rest = &rest[at..];
        if let Some(next) = rest.strip_prefix('\n') {
            out.push(Line::from(std::mem::take(&mut spans)));
            rest = next;
        } else if let Some(seq) = rest.strip_prefix("\x1b[") {
            let end = seq.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(seq.len());
            if seq[end..].starts_with('m') {
                style = sgr(&seq[..end], style);
            }
            rest = seq.get(end + 1..).unwrap_or("");
        } else {
            rest = rest.get(1..).unwrap_or("");
        }
    }
    if !spans.is_empty() {
        out.push(Line::from(spans));
    }
    out
}

fn sgr(codes: &str, mut style: Style) -> Style {
    let t = theme();
    let named = |n: u8| match n % 8 {
        1 => Some(t.bad),
        2 => Some(t.good),
        3 => Some(t.warn),
        4 => Some(t.info),
        5 => Some(t.accent),
        6 => Some(t.code),
        _ => None, // black and white: the terminal's own text colour
    };
    let mut nums = codes.split(';').map(|n| n.parse::<u8>().unwrap_or(0));
    while let Some(n) = nums.next() {
        match n {
            0 => style = plain(),
            1 => style = style.bold(),
            3 => style = style.italic(),
            4 => style = style.underlined(),
            30..=37 => style.fg = named(n - 30),
            90..=97 => style.fg = named(n - 90),
            38 if nums.next() == Some(5) => style.fg = named(nums.next().unwrap_or(0)),
            39 => style.fg = None,
            _ => {}
        }
    }
    style
}

/// Colours a line of Rust. `in_comment` remembers a `/* */` that goes on.
pub fn highlight(text: &str, in_comment: &mut bool) -> Vec<Span<'static>> {
    const KEYWORDS: &str = " as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while ";
    let mut out: Vec<Span<'static>> = vec![];
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let word = |s: &str| s.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(s.len());
        let (len, style) = if *in_comment || rest.starts_with("/*") {
            let end = rest.find("*/");
            *in_comment = end.is_none();
            (end.map_or(rest.len(), |e| e + 2), dim())
        } else if rest.starts_with("//") {
            (rest.len(), dim())
        } else if c == '"' {
            let mut escaped = false;
            let end = rest[1..].find(|c| {
                let done = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                done
            });
            (end.map_or(rest.len(), |e| e + 2), good())
        } else if c == '\'' {
            // A character has a second quote soon, a lifetime doesn't.
            let end = rest[1..]
                .char_indices()
                .skip(1)
                .take(9)
                .find(|(i, c)| *c == '\'' && !rest[1..].starts_with("\\'") | (*i > 1));
            match end {
                Some((e, _)) if e <= 4 || rest[1..].starts_with('\\') => (e + 2, good()),
                _ => (1 + word(&rest[1..]), warn()),
            }
        } else if c.is_ascii_digit() {
            (word(rest), warn())
        } else if c.is_alphabetic() || c == '_' {
            let n = word(rest);
            let style = if KEYWORDS.contains(&format!(" {} ", &rest[..n])) {
                accent()
            } else if rest[n..].starts_with('!') && !rest[n..].starts_with("!=")
                || rest[n..].starts_with('(')
            {
                Style::new().fg(theme().info)
            } else if c.is_uppercase() {
                code()
            } else {
                plain()
            };
            (n, style)
        } else {
            (c.len_utf8(), plain())
        };
        match out.last_mut() {
            Some(s) if s.style == style => s.content.to_mut().push_str(&rest[..len]),
            _ => out.push(span(&rest[..len], style)),
        }
        rest = &rest[len..];
    }
    out
}

/// A whole file with colours.
pub fn source(name: &str, text: &str) -> Lines {
    let mut in_comment = false;
    let colour = |l: &str| {
        let l = l.replace('\t', "    ");
        if name.ends_with(".rs") {
            highlight(&l, &mut in_comment)
        } else {
            vec![span(l.clone(), if l.trim_start().starts_with('#') { dim() } else { plain() })]
        }
    };
    text.trim_end().lines().map(colour).map(Line::from).collect()
}

// --- small pieces ----------------------------------------------------------

pub fn count(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

pub fn bar(done: usize, total: usize, width: usize) -> Vec<Span<'static>> {
    let mut n = done * width / total.max(1);
    if done > 0 {
        n = n.max(1);
    }
    let style = if done == total { good() } else { accent() };
    vec![span("━".repeat(n), style), span("─".repeat(width - n), dim())]
}

pub fn level(n: u8) -> Vec<Span<'static>> {
    let n = usize::from(n.min(5));
    vec![span("★".repeat(n), warn()), span("☆".repeat(5 - n), dim())]
}

/// The status symbol of an exercise in lists.
pub fn mark(s: &State, e: &Exercise, current: &Exercise) -> Span<'static> {
    if s.is_due(&e.id) || s.get(&e.id).is_some_and(|r| r.reviewing) {
        span("↻", warn())
    } else if s.solved(&e.id) {
        span("✓", good())
    } else if e.id == current.id {
        span("▶", title())
    } else if s.get(&e.id).is_some_and(|r| r.attempts > 0) {
        span("◐", warn())
    } else {
        span("·", dim())
    }
}

pub fn stats_line(c: &Course, s: &State, bar_width: usize) -> Line<'static> {
    let (done, all) = (s.solved_in(&c.exercises), c.exercises.len());
    let mut spans = bar(done, all, bar_width);
    spans.push(span(format!(" {done}/{all}"), plain()));
    spans.push(span(format!("   {}", state::rank(done, all)), accent()));
    spans.push(span(format!("   {} XP", s.xp()), warn()));
    if let n @ 1.. = s.streak() {
        spans.push(span(format!("   {n}-day streak"), good()));
    }
    Line::from(spans)
}

/// The logo: an orange crab, and lettering that goes from red to gold.
pub fn banner() -> Lines {
    let t = theme();
    let end = logo::LOGO.lines().map(str::len).max().unwrap_or(1);
    let mix = |a: u8, b: u8, x: usize| {
        let (len, x) = ((end - logo::SPLIT) as i32, x as i32);
        (i32::from(a) + (i32::from(b) - i32::from(a)) * x / len) as u8
    };
    let draw = |l: &'static str| {
        let (crab, letters) = l.split_at(logo::SPLIT.min(l.len()));
        let mut spans = vec![span(crab, Style::new().fg(t.crab).bold())];
        for (x, ch) in letters.chars().enumerate() {
            let [a, b] = t.ink;
            let blend = rgb(mix(a.0, b.0, x), mix(a.1, b.1, x), mix(a.2, b.2, x), t.truecolor);
            let c = if t.crab == Color::Reset { t.crab } else { blend };
            match spans.last_mut() {
                Some(s) if ch == ' ' || s.style.fg == Some(c) => s.content.to_mut().push(ch),
                _ => spans.push(span(ch.to_string(), Style::new().fg(c).bold())),
            }
        }
        Line::from(spans)
    };
    logo::LOGO.lines().map(draw).collect()
}

/// Title, place in the course, kind, difficulty and concepts.
pub fn header(c: &Course, e: &Exercise) -> Lines {
    let place =
        format!("  {} · {}/{} · {}", e.id, e.number, c.exercises.len(), c.chapter_of(e).title);
    let mut about = vec![span(e.kind.clone(), bold()), Span::raw("  ")];
    about.extend(level(e.level));
    about.push(span(format!("  {}", e.concepts.join(", ")), dim()));
    vec![Line::from(vec![span(e.title.clone(), title()), span(place, dim())]), Line::from(about)]
}

fn tip_box(tip: &Tip, width: usize) -> Lines {
    let mut lines = prose(&tip.why, width - 4);
    lines.extend(bullet(span("→ ", good().bold()), prose(&tip.fix, width - 6)));
    boxed("In plain English", lines, width)
}

pub fn hints(e: &Exercise, shown: usize, width: usize) -> Lines {
    let mut out = vec![];
    for (i, h) in e.hints.iter().take(shown).enumerate() {
        out.push(line(format!("Hint {} of {}", i + 1, e.hints.len()), warn().bold()));
        out.extend(bullet(Span::raw("  "), prose(h, width - 2)));
        out.push(Line::default());
    }
    if shown >= e.hints.len() && !e.docs.is_empty() {
        out.push(line("Read more", bold()));
        out.extend(e.docs.iter().map(|d| line(format!("  {d}"), Style::new().fg(theme().info))));
    }
    trimmed(out)
}

fn trimmed(mut lines: Lines) -> Lines {
    while lines.last().is_some_and(|l| l.width() == 0) {
        lines.pop();
    }
    lines
}

/// The task: the comment at the top of the file to edit.
pub fn task(c: &Course, e: &Exercise) -> Lines {
    let text = std::fs::read_to_string(c.originals_dir(e).join(&e.edit[0]))
        .or_else(|_| std::fs::read_to_string(c.dir(e).join(&e.edit[0])))
        .unwrap_or_default();
    let intro = text.len() - diff::without_intro(&text).len();
    let mut out = vec![];
    for l in text[..intro].lines().skip(1) {
        let l = l.trim_start_matches(['/', '#']);
        let l = l.strip_prefix(' ').unwrap_or(l);
        out.push(if l.starts_with("    ") {
            let mut spans = highlight(l, &mut false);
            spans.insert(0, Span::raw(""));
            Line::from(spans)
        } else if let Some((key, rest)) =
            l.split_once(':').filter(|(k, _)| ["YOUR TASK", "Check it", "Stuck?"].contains(k))
        {
            let mut spans = vec![span(format!("{key}:"), title())];
            spans.extend(rich(rest, plain()));
            Line::from(spans)
        } else {
            Line::from(rich(l, plain()))
        });
    }
    let start = out.iter().position(|l| l.width() > 0).unwrap_or(0);
    trimmed(out.split_off(start))
}

pub fn solution(c: &Course, e: &Exercise) -> Lines {
    let mut out = vec![];
    for f in &e.edit {
        let path = format!("solutions/{}/{f}", e.path);
        out.push(line(&path, accent()));
        out.push(Line::default());
        match std::fs::read_to_string(c.root.join(&path)) {
            Ok(text) => out.extend(source(f, &text)),
            Err(err) => out.push(line(format!("can't read it: {err}"), bad())),
        }
        out.push(Line::default());
    }
    trimmed(out)
}

/// Your code against ours.
pub fn comparison(c: &Course, e: &Exercise) -> Lines {
    let mut out = vec![Line::from(vec![
        span("- yours", bad()),
        span("   + ours", good()),
        span("   Different isn't wrong: both pass.", dim()),
    ])];
    for f in &e.edit {
        let read =
            |dir: std::path::PathBuf| std::fs::read_to_string(dir.join(f)).unwrap_or_default();
        let (mine, ours) = (read(c.dir(e)), read(c.solution_dir(e)));
        out.extend([Line::default(), line(f, accent()), Line::default()]);
        let changes = diff::diff(diff::without_intro(&mine), diff::without_intro(&ours), 3);
        if matches!(changes[..], [] | [diff::Line::Skipped(_)]) {
            out.push(line("  The same as ours, line for line.", good()));
            continue;
        }
        for l in changes {
            out.push(match l {
                diff::Line::Same(t) => line(format!("  {}", t.replace('\t', "    ")), dim()),
                diff::Line::Old(t) => line(format!("- {}", t.replace('\t', "    ")), bad()),
                diff::Line::New(t) => line(format!("+ {}", t.replace('\t', "    ")), good()),
                diff::Line::Skipped(n) => {
                    line(format!("  ⋯ {} the same", count(n, "line")), dim().italic())
                }
            });
        }
    }
    out
}

// --- results ---------------------------------------------------------------

/// The most errors, tests and lines of output to show. `--raw` shows all.
const MAX: usize = 3;
const MAX_LINES: usize = 30;

/// Everything to say about a check. The first problem gets all the space,
/// because repairing it often repairs the others too.
pub fn result(c: &Course, e: &Exercise, r: &Report, width: usize) -> Lines {
    let v = View { c, e, width: width.max(30) };
    let head = |ok: bool, text: String| {
        let style = if ok { good() } else { bad() };
        let mark = if ok { "✓ " } else { "✗ " };
        let took = format!("  {:.1} s", r.took.as_secs_f32());
        vec![
            Line::from(vec![span(mark, style.bold()), span(text, style.bold()), span(took, dim())]),
            Line::default(),
        ]
    };
    let mut out;
    match &r.outcome {
        Outcome::Passed => {
            out = head(true, "Solved!".into());
            if e.mode == Mode::Run {
                out.push(line("Program output", bold()));
                out.extend(v.quote(&r.stdout, MAX_LINES));
            } else {
                out.push(line(format!("{} pass.", count(r.tests_passed, "test")), plain()));
            }
            if !r.warnings.is_empty() {
                out.extend([
                    Line::default(),
                    line("It works, but the compiler has a remark:", warn()),
                ]);
                out.extend(v.summary(&r.warnings));
            }
        }
        Outcome::Build(errors) => {
            out = head(false, format!("Doesn't compile yet: {}", count(errors.len(), "error")));
            out.extend(v.diagnostics(errors));
        }
        Outcome::Clippy(remarks) => {
            out = head(
                false,
                format!("It works, but Clippy has {}", count(remarks.len(), "suggestion")),
            );
            out.extend(v.diagnostics(remarks));
        }
        Outcome::Output { want, got } => {
            out = head(false, "It runs, but prints something else".into());
            out.extend(v.output(want, got));
        }
        Outcome::Crash { status, stdout, stderr } => {
            out = head(false, "It compiles, but crashes".into());
            if !stdout.trim().is_empty() && e.mode == Mode::Run {
                out.push(line("Printed before the crash", bold()));
                out.extend(v.quote(stdout, 10));
                out.push(Line::default());
            }
            let text = if stderr.trim().is_empty() { status } else { stderr };
            out.extend(v.panic(text));
            if let Some(tip) = explain::panic(&format!("{stderr}\n{status}")) {
                out.push(Line::default());
                out.extend(tip_box(&tip, v.width));
            }
        }
        Outcome::Tests { passed, failed } if failed[0].name.starts_with("no ") => {
            let _ = passed;
            out = head(false, "Nothing was tested".into());
            out.extend(prose(&failed[0].output, v.width));
        }
        Outcome::Tests { passed, failed } => {
            out = head(
                false,
                format!("It compiles, and {passed} of {} tests pass", passed + failed.len()),
            );
            out.extend(v.failures(failed));
        }
        Outcome::TestsRejectCorrectCode(failed) => {
            out = head(false, "Your tests fail on correct code".into());
            out.extend(prose(
                &format!(
                    "The code in `{}` is right, so the expectation in the test must be wrong.",
                    e.target
                ),
                v.width,
            ));
            out.push(Line::default());
            out.extend(v.failures(failed));
        }
        Outcome::Mutants(all) => {
            let missed = all.iter().filter(|m| !m.caught).count();
            out = head(
                false,
                format!(
                    "Your tests pass, but {} of {} planted bugs got through",
                    missed,
                    all.len()
                ),
            );
            for m in all {
                let mark = if m.caught {
                    span("✓ caught  ", good())
                } else {
                    span("✗ missed  ", bad())
                };
                out.extend(bullet(mark, prose(&m.description, v.width - 10)));
            }
            out.push(Line::default());
            out.extend(prose("For each missed bug, add a test with an input where the buggy code gives another result.", v.width));
        }
        Outcome::TimedOut(limit) => {
            out = head(false, format!("Stopped after {} seconds", limit.as_secs()));
            out.extend(prose("It never finished. Look for a loop that can't end, a deadlock, or something that waits for an event that never comes.", v.width));
        }
        Outcome::Cargo(text) => {
            out = head(false, "Cargo couldn't check this".into());
            out.extend(v.quote(&v.paths(text), MAX_LINES));
            let offline =
                ["failed to download", "Could not resolve", "download of", "network", "spurious"];
            if offline.iter().any(|w| text.contains(w)) {
                out.push(Line::default());
                out.extend(prose("This exercise needs a crate that has to be downloaded once, and that failed. Check your internet connection and try again.", v.width));
            }
        }
        Outcome::Cancelled => out = vec![line("Stopped.", dim())],
    }
    trimmed(out)
}

struct View<'a> {
    c: &'a Course,
    e: &'a Exercise,
    width: usize,
}

impl View<'_> {
    /// Cargo's paths start in the `exercises` folder. Ours start one above, so
    /// that you can click on them.
    fn paths(&self, text: &str) -> String {
        let here = format!("{}/", self.e.path);
        let windows = here.replace('/', "\\");
        let text = text.replace(&windows, &here).replace(&format!("exercises/{here}"), &here);
        text.replace(&here, &format!("exercises/{here}"))
    }

    fn quote(&self, text: &str, max: usize) -> Lines {
        let gutter = || span("│ ", dim());
        let all: Vec<&str> = text.trim_end().lines().collect();
        let mut out = vec![];
        for l in all.iter().take(max) {
            let l = line(l.replace('\t', "    "), plain());
            for mut l in wrap(l, self.width - 4, vec![]) {
                l.spans.insert(0, gutter());
                out.push(l);
            }
        }
        if all.len() > max {
            out.push(line(
                format!("⋯ {} more, --raw shows everything", count(all.len() - max, "line")),
                dim(),
            ));
        }
        out
    }

    fn diagnostics(&self, all: &[Diagnostic]) -> Lines {
        let Some(first) = all.first() else { return vec![] };
        let mut out = vec![];
        for l in from_ansi(self.paths(&first.ansi).trim_end()) {
            out.extend(self.wrap_rustc(l));
        }
        if let Some(tip) = explain::diagnostic(first) {
            out.push(Line::default());
            out.extend(tip_box(&tip, self.width));
        }
        if all.len() > 1 {
            let more = format!("{} after this one", count(all.len() - 1, "problem"));
            out.extend([Line::default(), line(more, bold())]);
            out.extend(self.summary(&all[1..]));
        }
        out
    }

    /// Wraps a line of rustc's drawing and keeps its left edge.
    fn wrap_rustc(&self, l: Line<'static>) -> Lines {
        let text: String = l.spans.iter().map(|s| s.content.as_ref()).collect();
        let lead =
            text.len() - text.trim_start_matches(|c: char| c == ' ' || c.is_ascii_digit()).len();
        let indent = match text[lead..].chars().next() {
            Some('|') => {
                vec![span(format!("{}| ", " ".repeat(lead)), Style::new().fg(theme().info).bold())]
            }
            Some('=') => vec![Span::raw(" ".repeat(lead + 2))],
            _ => vec![Span::raw(" ".repeat((text.len() - text.trim_start().len()).min(20)))],
        };
        wrap(l, self.width, indent)
    }

    fn summary(&self, all: &[Diagnostic]) -> Lines {
        let mut out = vec![];
        for d in all.iter().take(MAX * 2) {
            let place = format!(
                "{}:{}:{}",
                d.file.rsplit('/').next().unwrap_or_default(),
                d.line,
                d.column
            );
            let first = d.message.lines().next().unwrap_or_default();
            let mark = span("  • ", if d.error { bad() } else { warn() });
            let mut text = vec![span(format!("{place}  "), accent())];
            text.extend(rich(first, plain()));
            out.extend(bullet(mark, wrap(Line::from(text), self.width - 4, vec![])));
        }
        if all.len() > MAX * 2 {
            out.push(line(format!("  ⋯ and {} more", all.len() - MAX * 2), dim()));
        }
        out
    }

    fn output(&self, want: &str, got: &str) -> Lines {
        let (want, got): (Vec<&str>, Vec<&str>) = (want.lines().collect(), got.lines().collect());
        let mut out = vec![line("Your output, line by line", bold())];
        let show = |t: Option<&&str>, none: &str| match t {
            Some(&"") => span("(empty line)", dim().italic()),
            Some(t) => Span::raw(t.replace('\t', "→   ")),
            None => span(none.to_string(), dim().italic()),
        };
        for i in 0..want.len().max(got.len()) {
            if i == MAX_LINES {
                out.push(line("  ⋯", dim()));
                break;
            }
            let number = span(format!("{:>4}  ", i + 1), dim());
            let (w, g) = (want.get(i), got.get(i));
            let parts = if w == g {
                vec![(vec![number, span("✓      ", good())], show(g, ""))]
            } else {
                vec![
                    (vec![number, span("✗ got  ", bad())], show(g, "(nothing)")),
                    (vec![Span::raw("        "), span("want ", warn())], show(w, "(nothing more)")),
                ]
            };
            for (mut spans, text) in parts {
                spans.push(text);
                out.extend(wrap(Line::from(spans), self.width, vec![Span::raw(" ".repeat(13))]));
            }
        }
        if let Some((w, g)) = want.iter().zip(&got).find(|(w, g)| w != g)
            && w.split_whitespace().eq(g.split_whitespace())
        {
            out.push(Line::default());
            out.push(line("Only the spaces are different.", warn()));
        }
        out
    }

    fn failures(&self, failed: &[Failure]) -> Lines {
        let mut out = vec![];
        for (i, f) in failed.iter().enumerate() {
            let name = f.name.rsplit("::").next().unwrap_or(&f.name).replace('_', " ");
            out.push(Line::from(vec![span("✗ ", bad().bold()), span(name, bold())]));
            if i < MAX {
                for mut l in self.panic(&f.output) {
                    l.spans.insert(0, Span::raw("  "));
                    out.push(l);
                }
                if let Some(tip) = explain::panic(&f.output).filter(|_| i == 0) {
                    out.push(Line::default());
                    out.extend(tip_box(&tip, self.width));
                }
                out.push(Line::default());
            }
        }
        out
    }

    /// A panic: what went wrong, the values, and the line of code.
    fn panic(&self, output: &str) -> Lines {
        let width = self.width - 2;
        let lines: Vec<&str> = output.lines().collect();
        let Some(at) =
            lines.iter().position(|l| l.starts_with("thread '") && l.contains(" panicked at "))
        else {
            return if output.trim().is_empty() {
                vec![line("It failed without a message.", dim())]
            } else {
                self.quote(output, 14)
            };
        };
        let mut out = vec![];
        let printed = lines[..at].join("\n");
        if !printed.trim().is_empty() {
            out.extend(self.quote(printed.trim(), 8));
        }
        let end = |l: &&str| {
            !l.starts_with("note: ")
                && !l.starts_with("stack backtrace:")
                && !(l.starts_with("thread '") && l.contains(" panicked at "))
        };
        let message: Vec<&str> = lines[at + 1..].iter().copied().take_while(end).collect();
        let mut shown = 0;
        for l in &message {
            let t = l.trim_start();
            let (key, value) = t.split_once(": ").unwrap_or((t, ""));
            if l.is_empty() || shown == 20 {
                continue;
            }
            shown += 1;
            if matches!(key, "left" | "right") && l.starts_with(' ') {
                let label = span(format!("{key:>7}  "), if key == "left" { bad() } else { good() });
                out.extend(bullet(
                    label,
                    wrap(line(value.replace('\t', "    "), plain()), width - 9, vec![]),
                ));
            } else {
                // The reason the author gave says more than the comparison.
                let text = l.strip_prefix("assertion `left == right` failed: ").unwrap_or(l);
                out.extend(wrap(line(text.replace('\t', "    "), plain()), width, vec![]));
            }
        }
        let place =
            lines[at].split(" panicked at ").nth(1).unwrap_or_default().trim_end_matches(':');
        let place = self.paths(place);
        out.push(Line::from(vec![span("at ", dim()), span(place.clone(), accent())]));
        out.extend(self.statement(&place));
        out
    }

    /// The source code at `file:line:column`, up to the end of the statement.
    fn statement(&self, place: &str) -> Lines {
        let mut parts = place.rsplitn(3, ':');
        let (_, n, file) = (parts.next(), parts.next(), parts.next());
        let (Some(n), Some(file)) = (n.and_then(|n| n.parse::<usize>().ok()), file) else {
            return vec![];
        };
        if !file.starts_with("exercises/") {
            return vec![]; // inside a library
        }
        let text = std::fs::read_to_string(self.c.root.join(file)).unwrap_or_default();
        let (mut open, mut out) = (0, vec![]);
        for (i, l) in text.lines().enumerate().skip(n.saturating_sub(1)).take(6) {
            let mut spans = vec![span(format!("{:>4} │ ", i + 1), dim())];
            spans.extend(highlight(&l.replace('\t', "    "), &mut false));
            out.extend(wrap(Line::from(spans), self.width - 2, vec![span("     │ ", dim())]));
            open += l.matches(['(', '[', '{']).count() as i32
                - l.matches([')', ']', '}']).count() as i32;
            if open <= 0 {
                break;
            }
        }
        out
    }
}

/// What a check in the terminal says while Cargo works.
pub struct Progress(std::sync::Arc<AtomicBool>, Option<std::thread::JoinHandle<()>>);

impl Progress {
    /// Shows a spinner on a terminal, and nothing elsewhere.
    pub fn start(live: crate::check::Live) -> Progress {
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        if !std::io::stderr().is_terminal() || !colours() {
            return Progress(stop, None);
        }
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            for i in 0.. {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                if i > 2 {
                    let text = live.lock().expect("no panic while locked").clone();
                    let text: String = text.chars().take(width().saturating_sub(16)).collect();
                    eprint!(
                        "\r\x1b[2K{} Checking  \x1b[2m{text}\x1b[0m",
                        SPINNER[i % SPINNER.len()]
                    );
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            eprint!("\r\x1b[2K");
        });
        Progress(stop, Some(thread))
    }
}

impl Drop for Progress {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
        if let Some(t) = self.1.take() {
            let _ = t.join();
        }
    }
}

pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::tests::demo;
    use std::time::Duration;

    pub fn text(lines: &[Line]) -> String {
        let row = |l: &Line| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>();
        lines.iter().map(row).collect::<Vec<_>>().join("\n")
    }

    fn report(outcome: Outcome) -> Report {
        Report {
            outcome,
            warnings: vec![],
            stdout: "hi\n".into(),
            tests_passed: 2,
            took: Duration::from_secs(1),
            raw: String::new(),
        }
    }

    #[test]
    fn wraps_at_spaces_and_keeps_wide_characters() {
        let l = wrap(line("one two three 🦀🦀 four", plain()), 12, vec![Span::raw("  ")]);
        assert_eq!(text(&l), "one two\n  three 🦀🦀\n  four");
        assert_eq!(text(&wrap(line("x".repeat(25), plain()), 10, vec![])).len(), 27);
    }

    #[test]
    fn shows_the_first_error_and_sums_up_the_rest() {
        let c = demo();
        let e = &c.exercises[1];
        let d = |line, message: &str| Diagnostic {
            error: true,
            code: "E0382".into(),
            message: message.into(),
            file: format!("{}/moves.rs", e.path),
            line,
            ansi: format!(
                "\x1b[1m\x1b[91merror[E0382]\x1b[0m: {message}\n \x1b[94m-->\x1b[0m {}/moves.rs:{line}:5\n",
                e.path
            ),
            ..Diagnostic::default()
        };
        let all = vec![d(4, "borrow of moved value: `a`"), d(9, "use of moved value: `b`")];
        let out = result(&c, e, &report(Outcome::Build(all)), 70);
        let shown = text(&out);
        for part in [
            "2 errors",
            "--> exercises/01_basics/moves/moves.rs:4:5",
            "In plain English",
            "`a` was moved",
            "1 problem after",
            "moves.rs:9",
        ] {
            assert!(shown.contains(part), "{part:?} is missing in\n{shown}");
        }
        assert!(out.iter().all(|l| l.width() <= 70), "{shown}");
    }

    #[test]
    fn shows_wrong_output_line_by_line() {
        let c = demo();
        let r = report(Outcome::Output { want: "a\nb  c".into(), got: "a\nb c\nd".into() });
        let shown = text(&result(&c, &c.exercises[0], &r, 60));
        assert!(
            shown.contains("✓      a")
                && shown.contains("✗ got  b c")
                && shown.contains("want b  c"),
            "{shown}"
        );
        assert!(shown.contains("(nothing more)") && shown.contains("Only the spaces"), "{shown}");
    }

    #[test]
    fn cleans_up_failed_assertions() {
        let c = demo();
        let output = "seen\n\nthread 'adds_up' (71) panicked at 01_basics/hello/tests.rs:3:5:\nassertion `left == right` failed: 1 + 1 is 2\n  left: 3\n right: 2\nnote: run with x";
        let failed = vec![Failure { name: "tests::adds_up".into(), output: output.into() }];
        let shown =
            text(&result(&c, &c.exercises[0], &report(Outcome::Tests { passed: 1, failed }), 60));
        for part in [
            "1 of 2 tests",
            "✗ adds up",
            "│ seen",
            "  1 + 1 is 2",
            "left  3",
            "right  2",
            "at exercises/01_basics/hello/tests.rs:3:5",
        ] {
            assert!(shown.contains(part), "{part:?} is missing in\n{shown}");
        }
        assert!(!shown.contains("assertion") && !shown.contains("note"), "{shown}");
    }

    #[test]
    fn colours_code_without_losing_text() {
        for l in [
            "let c = 'a'; // it's",
            "fn f<'a>(x: &'a str) -> char { '\\n' }",
            "\"a \\\" b\" + r#\"x\"# 1_000u32",
            "x /* y",
            "é '🦀' \"open",
        ] {
            let spans = highlight(l, &mut false);
            assert_eq!(spans.iter().map(|s| s.content.as_ref()).collect::<String>(), l);
        }
        assert_eq!(highlight("let", &mut false)[0].style, accent());
        assert_eq!(highlight("'a'", &mut false)[0].style, good());
        assert_eq!(highlight("'\\n'", &mut false).len(), 1);
    }

    #[test]
    fn falls_back_to_256_colours() {
        assert_eq!(rgb(255, 0, 0, false), Color::Indexed(196));
        assert_eq!(rgb(128, 128, 128, false), Color::Indexed(244));
        assert_eq!(rgb(1, 2, 3, true), Color::Rgb(1, 2, 3));
    }
}
