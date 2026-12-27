use patterns::{Command, can_stop, parse};

fn go(direction: char, steps: u32) -> Command {
    Command::Move { direction, steps }
}

fn say(text: &str) -> Command {
    Command::Say(text.to_string())
}

#[test]
fn stop_has_two_names() {
    assert_eq!(parse(&["stop"]), Command::Stop);
    assert_eq!(parse(&["halt"]), Command::Stop);
}

#[test]
fn stop_stands_alone() {
    assert_eq!(parse(&["stop", "talking"]), Command::Unknown, "`stop talking` is not a command");
}

#[test]
fn moving() {
    assert_eq!(parse(&["move", "n"]), go('n', 1));
    assert_eq!(parse(&["move", "w"]), go('w', 1));
    assert_eq!(parse(&["run", "s"]), go('s', 5));
}

#[test]
fn moving_needs_a_known_word_and_direction() {
    assert_eq!(parse(&["move"]), Command::Unknown);
    assert_eq!(parse(&["move", "up"]), Command::Unknown);
    assert_eq!(parse(&["fly", "n"]), Command::Unknown, "a robot can't fly, so it must not move");
    assert_eq!(parse(&["move", "n", "e"]), Command::Unknown);
}

#[test]
fn saying() {
    assert_eq!(parse(&["say", "good", "morning"]), say("good morning"));
    assert_eq!(parse(&["say", "n"]), say("n"), "`say n` says the letter n");
    assert_eq!(parse(&["say", "stop"]), say("stop"));
}

#[test]
fn saying_needs_a_word() {
    assert_eq!(parse(&["say"]), Command::Unknown);
}

#[test]
fn nothing_and_nonsense() {
    assert_eq!(parse(&[]), Command::Unknown);
    assert_eq!(parse(&["dance"]), Command::Unknown);
}

#[test]
fn owner_and_admin_can_stop() {
    assert!(can_stop(7, 7), "the owner can stop the robot");
    assert!(can_stop(0, 7), "the admin can stop every robot");
}

#[test]
fn strangers_can_not_stop() {
    assert!(!can_stop(8, 7), "user 8 is not the owner 7, and must not stop the robot");
}
