// default_methods: The default that would not go away (one possible solution)

pub trait Channel {
    fn name(&self) -> String;

    /// The longest text that this channel can carry.
    fn max_chars(&self) -> usize {
        1000
    }

    /// Cuts the text to the length that the channel allows.
    fn prepare(&self, text: &str) -> String {
        text.chars().take(self.max_chars()).collect()
    }
}

pub struct Email;
pub struct Sms;
pub struct Pager {
    pub display_size: usize,
}

impl Channel for Email {
    fn name(&self) -> String {
        "email".to_string()
    }
}

// `max_chars` was in `impl Sms { ... }`. That made a second, unrelated method
// that only has the same name. Code that goes through the trait, such as
// `prepare`, never sees it. Only what is in `impl Channel for Sms` replaces a
// default.
impl Channel for Sms {
    fn name(&self) -> String {
        "sms".to_string()
    }

    fn max_chars(&self) -> usize {
        160
    }
}

impl Channel for Pager {
    fn name(&self) -> String {
        "pager".to_string()
    }

    fn max_chars(&self) -> usize {
        self.display_size
    }
}
