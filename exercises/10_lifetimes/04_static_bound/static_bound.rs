// static_bound: 'static doesn't mean forever
//
// `Box<dyn Rule>` in a struct hides a small word: it means
// `Box<dyn Rule + 'static>`. You meet the same word when you start threads and
// async tasks. As a bound on a type, `'static` says:
//
//     "This value contains no reference that could become invalid."
//
// It does not say that the value lives forever, and also not that it must be a
// constant. A `String`, a `Vec<u32>` or a struct with such fields always fits,
// because it owns what it needs.
//
// So if the compiler demands `'static`, the usual answer is to let the value
// own its data. A function that demands `&'static str` from its callers only
// moves the problem to them, and `Box::leak` never gives the memory back.
//
// YOUR TASK: make it compile. The moderator has to work when the text of the
// settings is long gone, as the tests show.
//
// Check it:  cargo run -- check static_bound
// Stuck?     cargo run -- hint static_bound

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

struct BannedWord<'a> {
    word: &'a str,
}

impl Rule for BannedWord<'_> {
    fn problem(&self, message: &str) -> Option<String> {
        message.contains(self.word).then(|| format!("contains {}", self.word))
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
                Some(("ban", word)) => moderator.add(BannedWord { word }),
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
