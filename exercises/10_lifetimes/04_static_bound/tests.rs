use static_bound::{Moderator, Rule};

/// The settings are read from a file, and their text is gone at the end of
/// this function. The moderator goes on working.
fn start() -> Moderator {
    let settings = String::from("max 20\nban spam\nban casino\nmax many\n# nothing");
    Moderator::from_settings(&settings)
}

#[test]
fn good_messages_have_no_problems() {
    assert!(start().problems("Good morning!").is_empty());
}

#[test]
fn finds_banned_words() {
    assert_eq!(start().problems("buy spam"), ["contains spam"]);
    assert_eq!(start().problems("spam in a casino"), ["contains spam", "contains casino"]);
}

#[test]
fn finds_long_messages() {
    assert_eq!(start().problems("this message is far too long"), ["longer than 20"]);
}

#[test]
fn other_modules_can_add_rules() {
    // A rule of its own, with a name that is made while the program runs.
    struct NoShouting {
        reason: String,
    }
    impl Rule for NoShouting {
        fn problem(&self, message: &str) -> Option<String> {
            message.ends_with("!!!").then(|| self.reason.clone())
        }
    }
    let mut moderator = Moderator::default();
    moderator.add(NoShouting { reason: format!("more than {} marks", 2) });
    assert_eq!(moderator.problems("HELLO!!!"), ["more than 2 marks"]);
    assert!(moderator.problems("hello!").is_empty());
}
