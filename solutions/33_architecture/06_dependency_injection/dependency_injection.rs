// dependency_injection: Hand in the clock (one possible solution)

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

pub struct PasswordLinks {
    links: HashMap<String, Link>,
    // `Box<dyn ...>` keeps the type of the service simple. With type parameters,
    // `PasswordLinks<C, T>` would spread through the whole program. One virtual
    // call per link costs nothing that anybody could measure.
    clock: Box<dyn Clock>,
    tokens: Box<dyn TokenSource>,
}

impl PasswordLinks {
    pub fn new(clock: impl Clock + 'static, tokens: impl TokenSource + 'static) -> Self {
        PasswordLinks { links: HashMap::new(), clock: Box::new(clock), tokens: Box::new(tokens) }
    }

    /// Creates a link for a user and returns its token. Older links of the same
    /// user stop working.
    pub fn create(&mut self, user: &str) -> String {
        self.links.retain(|_, link| link.user != user);
        let token = self.tokens.next_token();
        self.links.insert(token.clone(), Link { user: user.to_string(), created: self.clock.now() });
        token
    }

    /// Uses a link. Returns the user if the token is right and not too old. When
    /// the 15 minutes are over, it is too late: 14:59 is fine, 15:00 is not.
    pub fn redeem(&mut self, token: &str) -> Option<String> {
        let link = self.links.remove(token)?;
        link.is_valid(self.clock.now()).then_some(link.user)
    }

    /// Forgets links that are too old, and returns how many there were.
    pub fn clean_up(&mut self) -> usize {
        let before = self.links.len();
        // Not `elapsed()`: that asks the clock of the system. One look at the
        // clock is also enough for all links.
        let now = self.clock.now();
        self.links.retain(|_, link| link.is_valid(now));
        before - self.links.len()
    }
}

impl Link {
    /// The rule exists only once. The time is a parameter here too.
    fn is_valid(&self, now: SystemTime) -> bool {
        // An error means that the clock was set back meanwhile. Then the link is
        // surely not too old.
        now.duration_since(self.created).unwrap_or(Duration::ZERO) < VALID_FOR
    }
}
