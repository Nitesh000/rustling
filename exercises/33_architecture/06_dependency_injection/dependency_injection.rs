// dependency_injection: Hand in the clock
//
// This service sends links for a new password. A link works once, and for 15
// minutes. How do you test that? Nobody wants a test that waits 15 minutes. The
// problem is that the code reaches for the clock by itself. Whatever a piece of
// code needs should be handed in from outside:
//
//     let service = Service::new(SystemClock);      // in main
//     let service = Service::new(fake_clock);       // in a test
//
// The same goes for random numbers, files and the network. No framework is
// needed: traits and a parameter of `new` are enough.
//
// YOUR TASK: `new` already gets a clock and a source for tokens, but nobody uses
// them. Change the service, so that it never asks the system itself. Then the
// tests can also show you a bug at the limit of the 15 minutes.
//
// Check it:  cargo run -- check dependency_injection
// Stuck?     cargo run -- hint dependency_injection

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

pub const VALID_FOR: Duration = Duration::from_secs(15 * 60);

pub trait Clock {
    fn now(&self) -> SystemTime;
}

pub trait TokenSource {
    /// A new text that nobody can guess.
    fn next_token(&self) -> String;
}

/// The real clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// Real tokens. (Good enough here. For passwords take the crate `rand`.)
pub struct RandomTokens;

impl TokenSource for RandomTokens {
    fn next_token(&self) -> String {
        format!("{:016x}", RandomState::new().hash_one("token"))
    }
}

/// So that a test can keep one half of the fake clock.
impl<C: Clock> Clock for Rc<C> {
    fn now(&self) -> SystemTime {
        (**self).now()
    }
}

struct Link {
    user: String,
    created: SystemTime,
}

#[derive(Default)]
pub struct PasswordLinks {
    links: HashMap<String, Link>,
}

impl PasswordLinks {
    pub fn new(clock: impl Clock + 'static, tokens: impl TokenSource + 'static) -> Self {
        let _ = (clock, tokens);
        PasswordLinks::default()
    }

    /// Creates a link for a user and returns its token. Older links of the same
    /// user stop working.
    pub fn create(&mut self, user: &str) -> String {
        self.links.retain(|_, link| link.user != user);
        let token = RandomTokens.next_token();
        self.links.insert(token.clone(), Link { user: user.to_string(), created: SystemTime::now() });
        token
    }

    /// Uses a link. Returns the user if the token is right and not too old. When
    /// the 15 minutes are over, it is too late: 14:59 is fine, 15:00 is not.
    pub fn redeem(&mut self, token: &str) -> Option<String> {
        let link = self.links.remove(token)?;
        // An error means that the clock was set back meanwhile. Then the link is
        // surely not too old.
        let age = SystemTime::now().duration_since(link.created).unwrap_or(Duration::ZERO);
        (age <= VALID_FOR).then_some(link.user)
    }

    /// Forgets links that are too old, and returns how many there were.
    pub fn clean_up(&mut self) -> usize {
        let before = self.links.len();
        self.links.retain(|_, link| link.created.elapsed().unwrap_or(Duration::ZERO) <= VALID_FOR);
        before - self.links.len()
    }
}
