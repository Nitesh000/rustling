// static_bound: 'static doesn't mean forever (one possible solution)

/// Checks messages in a chat.
pub trait Rule {
    /// What is wrong with the message, if anything.
    fn problem(&self, message: &str) -> Option<String>;
}

struct MaxLength {
    max: usize,
}

impl Rule for MaxLength {
    fn problem(&self, message: &str) -> Option<String> {
        (message.chars().count() > self.max).then(|| format!("longer than {}", self.max))
    }
}

// The rule stays in the moderator for an unknown time, so it owns its word.
// One small copy when the program starts is a good price for that.
struct BannedWord {
    word: String,
}

impl Rule for BannedWord {
    fn problem(&self, message: &str) -> Option<String> {
        message.contains(&self.word).then(|| format!("contains {}", self.word))
    }
}

#[derive(Default)]
pub struct Moderator {
    rules: Vec<Box<dyn Rule>>,
}

impl Moderator {
    /// Reads rules, one per line: "max 20" or "ban spam". Ignores the rest.
    pub fn from_settings(settings: &str) -> Moderator {
        let mut moderator = Moderator::default();
        for line in settings.lines() {
            match line.split_once(' ') {
                Some(("ban", word)) => moderator.add(BannedWord { word: word.to_string() }),
                Some(("max", number)) => {
                    if let Ok(max) = number.parse() {
                        moderator.add(MaxLength { max });
                    }
                }
                _ => {}
            }
        }
        moderator
    }

    pub fn add(&mut self, rule: impl Rule + 'static) {
        self.rules.push(Box::new(rule));
    }

    /// All problems of a message, in the order of the rules.
    pub fn problems(&self, message: &str) -> Vec<String> {
        self.rules.iter().filter_map(|rule| rule.problem(message)).collect()
    }
}
