// patterns: Commands for a robot
//
// A pattern describes what a value looks like, and gives names to its parts:
//
//     match numbers {
//         [] => "nothing",
//         [0, ..] => "starts with zero",
//         [first, rest @ ..] if rest.len() > 3 => "long",   // a "guard"
//         [1 | 2, 1..=9] => "one or two, then a digit",
//         _ => "something else",
//     }
//
// Rust tries the arms from top to bottom and takes the first one that fits.
// A plain name in a pattern doesn't compare: it fits everything and stores
// what it found.
//
// YOUR TASK: `parse` and `can_stop` compile, but they give wrong answers.
// Repair them. The compiler's warnings are worth reading.
//
// Check it:  cargo run -- check patterns
// Stuck?     cargo run -- hint patterns

#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Move { direction: char, steps: u32 },
    Say(String),
    Unknown,
}

/// Understands the words of a command:
///
/// - `stop` or `halt`
/// - `move` and a direction (`n`, `e`, `s` or `w`), which means one step.
///   `run` and a direction means five steps.
/// - `say` and at least one word
pub fn parse(words: &[&str]) -> Command {
    match words {
        ["stop" | "halt", ..] => Command::Stop,
        [word, direction @ ("n" | "e" | "s" | "w")] => {
            let steps = if *word == "run" { 5 } else { 1 };
            Command::Move { direction: direction.chars().next().unwrap_or('?'), steps }
        }
        ["say", text @ ..] => Command::Say(text.join(" ")),
        _ => Command::Unknown,
    }
}

/// The owner of a robot can always stop it. The admin, who has the user
/// number 0, can stop every robot. Nobody else can.
pub fn can_stop(user: u32, owner: u32) -> bool {
    match user {
        0 => true,
        owner => true,
        _ => false,
    }
}
