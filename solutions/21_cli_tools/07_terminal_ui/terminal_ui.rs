// terminal_ui: Programs with a screen (one possible solution)

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, List, ListState, Paragraph};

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
        match key {
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down if self.selected + 1 < self.builds.len() => self.selected += 1,
            KeyCode::Char(' ') => {
                // `get_mut`, because the list may be empty.
                if let Some(build) = self.builds.get_mut(self.selected) {
                    build.done = !build.done;
                }
            }
            KeyCode::Char('q') => self.quit = true,
            _ => {}
        }
    }

    /// Draws the whole screen.
    pub fn draw(&self, frame: &mut Frame) {
        let [main, status] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());

        let rows = self.builds.iter().map(|b| format!("[{}] {}", if b.done { 'x' } else { ' ' }, b.name));
        let list = List::new(rows).block(Block::bordered().title(" Builds ")).highlight_symbol("> ");
        // The state tells the widget which row must be visible. We make it from
        // `selected` each time, so there is only one truth.
        let mut state = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(list, main, &mut state);

        let done = self.builds.iter().filter(|b| b.done).count();
        frame.render_widget(Paragraph::new(format!("{done} of {} done", self.builds.len())), status);
    }
}
