// patterns: Commands for a robot (one possible solution)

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
        // Without `..` this fits exactly one word.
        ["stop" | "halt"] => Command::Stop,
        // `word` alone fitted everything, also "say n". Now only the two words
        // that we know get here.
        [word @ ("move" | "run"), direction @ ("n" | "e" | "s" | "w")] => {
            let steps = if *word == "run" { 5 } else { 1 };
            Command::Move { direction: direction.chars().next().unwrap_or('?'), steps }
        }
        // `text @ ..` also fits zero words, so we ask for a first one.
        ["say", text @ ..] if !text.is_empty() => Command::Say(text.join(" ")),
        _ => Command::Unknown,
    }
}

/// The owner of a robot can always stop it. The admin, who has the user
/// number 0, can stop every robot. Nobody else can.
pub fn can_stop(user: u32, owner: u32) -> bool {
    // As a pattern, `owner` was a new variable that fitted every user. To
    // compare with a variable, use a guard or `==`. Here `==` is simplest.
    user == 0 || user == owner
}
