//! Ferris and the lettering, shared by the terminal, the README and the website.

/// The plain text logo.
pub const LOGO: &str = r" (\/)             (\/)                   _   _ _
   \\  _/^^^^^\_  //     _ __ _   _ ___| |_| (_)_ __   __ _
    \\/  O   O  \//     | '__| | | / __| __| | | '_ \ / _` |
     (     w     )      | |  | |_| \__ \ |_| | | | | | (_| |
      '-._____.-'       |_|   \__,_|___/\__|_|_|_| |_|\__, |
     _/ _/   \_ \_                                    |___/";

/// The column where the crab ends and the lettering begins.
pub const SPLIT: usize = 23;

/// How Ferris feels about your last save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Idle,
    Working,
    Happy,
    Sad,
    Thinking,
}

/// A small Ferris, five lines high and 17 columns wide.
pub fn ferris(mood: Mood) -> [String; 5] {
    let (eyes, mouth, claw) = match mood {
        Mood::Idle => ("o   o", "w", "(\\/)"),
        Mood::Working => ("-   -", "~", "(\\/)"),
        Mood::Happy => ("^   ^", "v", "\\\\//"),
        Mood::Sad => ("x   x", "n", "(__)"),
        Mood::Thinking => ("o   O", ".", "(\\/)"),
    };
    [
        format!("{claw}         {claw}"),
        r"  \\ _/^^^\_ //  ".to_string(),
        format!("   \\( {eyes} )/   "),
        format!("    (   {mouth}   )    "),
        r"    _/'---'\_    ".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crab_stays_left_of_the_lettering() {
        for line in LOGO.lines() {
            assert!(line.is_ascii());
            assert_eq!(line.get(SPLIT - 1..SPLIT).unwrap_or(" "), " ", "{line}");
        }
    }

    #[test]
    fn every_mood_is_the_same_size() {
        for mood in [Mood::Idle, Mood::Working, Mood::Happy, Mood::Sad, Mood::Thinking] {
            for line in ferris(mood) {
                assert_eq!(line.chars().count(), 17, "{mood:?}: {line:?}");
            }
        }
    }
}
