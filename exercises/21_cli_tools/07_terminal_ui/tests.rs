use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use terminal_ui::App;

/// Draws the app and returns the lines of the screen.
fn screen(app: &App, width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..height).map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect::<String>()).collect()
}

fn press(app: &mut App, keys: &[KeyCode]) {
    for &key in keys {
        app.on_key(key);
    }
}

#[test]
fn space_switches_the_selected_build() {
    let mut app = App::new(&["api", "web"]);
    press(&mut app, &[KeyCode::Down, KeyCode::Char(' ')]);
    assert_eq!(app.builds.iter().map(|b| b.done).collect::<Vec<_>>(), [false, true]);
    press(&mut app, &[KeyCode::Char(' ')]);
    assert!(!app.builds[1].done, "a second press takes the mark away");
}

#[test]
fn the_selection_stops_at_both_ends() {
    let mut app = App::new(&["api", "web"]);
    press(&mut app, &[KeyCode::Up]);
    assert_eq!(app.selected, 0, "there is nothing above the first build");
    press(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Down]);
    assert_eq!(app.selected, 1, "there is nothing below the last build");
}

#[test]
fn only_q_quits() {
    let mut app = App::new(&["api"]);
    press(&mut app, &[KeyCode::Char('x'), KeyCode::Enter]);
    assert!(!app.quit);
    press(&mut app, &[KeyCode::Char('q')]);
    assert!(app.quit);
}

#[test]
fn an_empty_list_does_not_crash() {
    let mut app = App::new(&[]);
    press(&mut app, &[KeyCode::Down, KeyCode::Up, KeyCode::Char(' ')]);
    assert_eq!(app.selected, 0);
    assert_eq!(screen(&app, 20, 4)[3].trim_end(), "0 of 0 done");
}

#[test]
fn draws_the_screen_from_the_task() {
    let mut app = App::new(&["api", "web"]);
    press(&mut app, &[KeyCode::Char(' ')]);
    let want = [
        "┌ Builds ──────────┐",
        "│> [x] api         │",
        "│  [ ] web         │",
        "└──────────────────┘",
        "1 of 2 done         ",
    ];
    let got = screen(&app, 20, 5);
    assert_eq!(got, want, "\n{}\n", got.join("\n"));
}

#[test]
fn the_box_grows_with_the_window() {
    let app = App::new(&["api"]);
    let got = screen(&app, 30, 7);
    assert_eq!(got[0], format!("┌ Builds {}┐", "─".repeat(20)));
    assert!(got[5].starts_with('└'), "the box ends above the last line:\n{}", got.join("\n"));
    assert_eq!(got[6].trim_end(), "0 of 1 done");
}

#[test]
fn a_long_list_scrolls() {
    let names: Vec<String> = (1..=20).map(|i| format!("job{i}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut app = App::new(&names);
    press(&mut app, &[KeyCode::Down; 11]);
    let got = screen(&app, 20, 6);
    assert!(
        got.iter().any(|line| line.contains("> [ ] job12 ")),
        "job12 is selected, but it isn't on the screen:\n{}",
        got.join("\n")
    );
}

#[test]
fn a_tiny_window_does_not_crash() {
    let app = App::new(&["api", "web"]);
    for (width, height) in [(1, 1), (3, 2), (20, 1)] {
        screen(&app, width, height);
    }
}
