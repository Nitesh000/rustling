// terminal_ui: Programs with a screen
//
// `ratatui` draws whole screens in a terminal. Its idea is simple: keep your
// state in a struct, change it when a key comes, and draw EVERYTHING again from
// the state. The library finds out what really changed.
//
//     let [top, bottom] =
//         Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());
//     frame.render_widget(Paragraph::new("hello"), bottom);
//
// And you can test it without a terminal: a `TestBackend` is a screen in
// memory. (A real program calls `ratatui::run` and reads keys with
// `crossterm::event::read` in a loop.)
//
// YOUR TASK: finish this list of builds. With "api" selected it looks like this:
//
//     ┌ Builds ──────────┐
//     │> [x] api         │      up / down   select, and stop at both ends
//     │  [ ] web         │      space       switch between [x] and [ ]
//     └──────────────────┘      q           quit
//     1 of 2 done
//
// If the list is longer than the window, it scrolls with the selection. The
// widget `List` can do that, together with a `ListState`.
//
// Check it:  cargo run -- check terminal_ui
// Stuck?     cargo run -- hint terminal_ui

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    pub name: String,
    pub done: bool,
}

#[derive(Debug)]
pub struct App {
    pub builds: Vec<Build>,
    pub selected: usize,
    pub quit: bool,
}

impl App {
    pub fn new(names: &[&str]) -> Self {
        let builds = names.iter().map(|n| Build { name: n.to_string(), done: false }).collect();
        App { builds, selected: 0, quit: false }
    }

    /// Changes the state. Other keys do nothing.
    pub fn on_key(&mut self, key: KeyCode) {
        // TODO
        todo!("react to {key:?}")
    }

    /// Draws the whole screen.
    pub fn draw(&self, frame: &mut Frame) {
        // TODO
        todo!("draw {} builds on {}", self.builds.len(), frame.area())
    }
}
