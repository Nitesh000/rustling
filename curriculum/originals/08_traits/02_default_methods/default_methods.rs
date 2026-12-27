// default_methods: The default that would not go away
//
// A trait can bring a body for a method. Types get it for free, and can
// replace it with their own version:
//
//     trait Greet {
//         fn name(&self) -> String;                                // required
//         fn hello(&self) -> String { format!("Hi {}", self.name()) } // default
//     }
//
// Our app sends notifications by email, by text message (SMS) and to a pager.
// A text that is too long for its channel must be cut. This code compiles, and
// `Sms.max_chars()` even returns 160. But customers get text messages of 1000
// characters, and we pay for every one of them.
//
// YOUR TASK: find out why, and repair it. Leave the trait `Channel` as it is.
//
// Check it:  cargo run -- check default_methods
// Stuck?     cargo run -- hint default_methods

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

impl Channel for Sms {
    fn name(&self) -> String {
        "sms".to_string()
    }
}

impl Sms {
    pub fn max_chars(&self) -> usize {
        160
    }
}

impl Channel for Pager {
    fn name(&self) -> String {
        "pager".to_string()
    }
}

impl Pager {
    pub fn max_chars(&self) -> usize {
        self.display_size
    }
}
