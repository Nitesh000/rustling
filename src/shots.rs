//! `dev screenshot`: draws the dashboard as SVG, for the README and the website.

use std::path::Path;

use anyhow::{Context, Result};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

use crate::check::{Checker, Outcome, overlay, target_dir};
use crate::course::Course;
use crate::state::State;
use crate::tui::App;
use crate::ui;

const COLUMNS: u16 = 118;
const ROWS: u16 = 34;

/// The size of a character, and the space around the text.
const W: f32 = 8.4;
const H: f32 = 18.0;
const PAD: f32 = 16.0;
const BAR: f32 = 38.0;
const BACKGROUND: &str = "#191412";
const TEXT: &str = "#ece4dc";

pub fn write(c: &Course, dir: &Path) -> Result<()> {
    ui::force_dark();
    std::fs::create_dir_all(dir)?;

    // Someone who has solved the first chapters and works on borrowing.
    let ws = target_dir(&c.root).with_file_name("screenshot");
    let report_of = |id: &str| {
        let e = c.exercises.iter().find(|e| e.id == id)?;
        overlay(&c.root.join("exercises"), &ws, &[e]).ok()?;
        let r = Checker::in_workspace(c, ws.clone()).check(e);
        let known = |code: &str| ["E0597", "E0502", "E0382"].contains(&code);
        let borrowed = matches!(&r.outcome, Outcome::Build(d) if known(&d[0].code));
        borrowed.then_some((e, r))
    };
    let found = ["dangling", "moves", "vectors2"].into_iter().find_map(report_of);
    let _ = std::fs::remove_dir_all(&ws);
    let (e, report) = found.context("no exercise starts with a borrow checker error")?;

    let mut s = State::default();
    let now = s.now();
    for x in &c.exercises[..e.number - 1] {
        let days_ago = (e.number - x.number) as i64 / 4;
        s.clock = Some(now - days_ago * 86_400);
        s.mark_solved(x);
        if days_ago > 3 {
            s.start_over(&x.id); // reviewed yesterday
            s.clock = Some(now - 86_400);
            s.mark_solved(x);
        }
    }
    s.clock = Some(now);
    s.current.clone_from(&e.id);
    s.record(&e.id).attempts = 2;
    s.record(&e.id).hints = 1;

    let mut app = App::new(c.clone(), s);
    std::fs::write(dir.join("dashboard.svg"), picture(&mut app)?)?;
    app.pose(e.number - 1, report);
    std::fs::write(dir.join("workbench.svg"), picture(&mut app)?)?;
    println!("Wrote dashboard.svg and workbench.svg to {}", dir.display());
    Ok(())
}

fn picture(app: &mut App) -> Result<String> {
    let mut terminal = Terminal::new(TestBackend::new(COLUMNS, ROWS))?;
    terminal.draw(|f| app.draw(f))?;
    Ok(svg(terminal.backend().buffer()))
}

/// A terminal window with the contents of a buffer.
fn svg(buf: &Buffer) -> String {
    let (cols, rows) = (buf.area.width, buf.area.height);
    let (width, height) = (f32::from(cols) * W + 2.0 * PAD, f32::from(rows) * H + BAR + PAD);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" \
         font-family=\"'JetBrains Mono','DejaVu Sans Mono',Menlo,Consolas,monospace\" font-size=\"14\" style=\"font-variant-ligatures:none\">\n\
         <rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"{BACKGROUND}\" stroke=\"#4a3f38\"/>\n",
        width - 1.0,
        height - 1.0,
    );
    for (i, colour) in ["#f4622a", "#f2b84b", "#8bd47e"].iter().enumerate() {
        out.push_str(&format!(
            "<circle cx=\"{}\" cy=\"19\" r=\"5.5\" fill=\"{colour}\"/>\n",
            21 + i * 19
        ));
    }
    out.push_str(&format!("<text x=\"{}\" y=\"23\" fill=\"#978f87\" font-size=\"12\" text-anchor=\"middle\">cargo run</text>\n", width / 2.0));

    for y in 0..rows {
        let top = BAR + f32::from(y) * H;
        let mut x = 0;
        while x < cols {
            let style = (buf[(x, y)].fg, buf[(x, y)].modifier);
            let start = x;
            let mut text = String::new();
            while x < cols && (buf[(x, y)].fg, buf[(x, y)].modifier) == style {
                text.push_str(buf[(x, y)].symbol());
                x += 1;
            }
            run(&mut out, start, top, &text, style);
        }
    }
    out.push_str("</svg>\n");
    out
}

/// Characters in a row with the same style.
fn run(out: &mut String, column: u16, top: f32, text: &str, (fg, modifier): (Color, Modifier)) {
    let mut colour = hex(fg);
    let left = |i: usize| PAD + (f32::from(column) + i as f32) * W;
    if modifier.contains(Modifier::REVERSED) {
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{top}\" width=\"{:.1}\" height=\"{H}\" fill=\"{colour}\"/>\n",
            left(0),
            text.chars().count() as f32 * W
        ));
        colour = BACKGROUND.to_string();
    }
    let mut style = String::new();
    if modifier.contains(Modifier::BOLD) {
        style.push_str(" font-weight=\"bold\"");
    }
    if modifier.contains(Modifier::ITALIC) {
        style.push_str(" font-style=\"italic\"");
    }
    // Lines are drawn as shapes, so that they connect in every font.
    let chars: Vec<char> = text.chars().collect();
    let (mut i, middle) = (0, top + H / 2.0);
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        if c == ' ' {
            i += 1;
            continue;
        }
        if "─━│╭╮╰╯".contains(c) {
            while i < chars.len() && chars[i] == c {
                i += 1;
            }
            let (x1, x2, mid) = (left(start), left(i), left(start) + W / 2.0);
            let path = match c {
                '│' => format!("M{mid:.1} {top}v{H}"),
                '╭' => format!(
                    "M{mid:.1} {}V{}Q{mid:.1} {middle} {x2:.1} {middle}",
                    top + H,
                    middle + 4.0
                ),
                '╮' => format!(
                    "M{mid:.1} {}V{}Q{mid:.1} {middle} {x1:.1} {middle}",
                    top + H,
                    middle + 4.0
                ),
                '╰' => {
                    format!("M{mid:.1} {top}V{}Q{mid:.1} {middle} {x2:.1} {middle}", middle - 4.0)
                }
                '╯' => {
                    format!("M{mid:.1} {top}V{}Q{mid:.1} {middle} {x1:.1} {middle}", middle - 4.0)
                }
                _ => format!("M{x1:.1} {middle}H{x2:.1}"),
            };
            let (stroke, opacity) = if c == '━' { (4.0, 1.0) } else { (1.2, 0.6) };
            out.push_str(&format!("<path d=\"{path}\" stroke=\"{colour}\" stroke-width=\"{stroke}\" stroke-opacity=\"{opacity}\" fill=\"none\"/>\n"));
            continue;
        }
        while i < chars.len() && !"─━│╭╮╰╯".contains(chars[i]) {
            // Two spaces end a word, which keeps columns in place in other fonts.
            if chars[i] == ' ' && chars.get(i + 1).is_none_or(|c| *c == ' ') {
                break;
            }
            i += 1;
        }
        let word: String = chars[start..i].iter().collect();
        let word = word.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" textLength=\"{:.1}\" fill=\"{colour}\"{style} xml:space=\"preserve\">{word}</text>\n",
            left(start),
            top + 13.5,
            (i - start) as f32 * W,
        ));
    }
}

fn hex(c: Color) -> String {
    match c {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        _ => TEXT.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;
    use ratatui::style::Style;

    #[test]
    fn draws_text_and_lines() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 12, 1));
        buf.set_string(0, 0, "│ a<b  ━━", Style::new().fg(Color::Rgb(1, 2, 3)));
        let out = svg(&buf);
        assert!(out.contains("fill=\"#010203\" xml:space=\"preserve\">a&lt;b</text>"), "{out}");
        assert_eq!(out.matches("<path").count(), 2);
    }
}
