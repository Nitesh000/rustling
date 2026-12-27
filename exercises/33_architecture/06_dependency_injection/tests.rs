use dependency_injection::{Clock, PasswordLinks, RandomTokens, SystemClock, TokenSource, VALID_FOR};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

const SECOND: Duration = Duration::from_secs(1);

/// A clock that only moves when the test wants it to.
struct FakeClock(Cell<SystemTime>);

impl FakeClock {
    fn forward(&self, by: Duration) {
        self.0.set(self.0.get() + by);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> SystemTime {
        self.0.get()
    }
}

/// token-1, token-2, ...
#[derive(Default)]
struct Numbered(Cell<u32>);

impl TokenSource for Numbered {
    fn next_token(&self) -> String {
        self.0.set(self.0.get() + 1);
        format!("token-{}", self.0.get())
    }
}

fn setup() -> (PasswordLinks, Rc<FakeClock>) {
    let clock = Rc::new(FakeClock(Cell::new(SystemTime::UNIX_EPOCH + SECOND * 1_000_000)));
    (PasswordLinks::new(clock.clone(), Numbered::default()), clock)
}

#[test]
fn the_tokens_come_from_outside() {
    let (mut links, _) = setup();
    assert_eq!(links.create("ada"), "token-1", "use the source that `new` was given");
    assert_eq!(links.create("bob"), "token-2");
}

#[test]
fn a_link_works_once() {
    let (mut links, _) = setup();
    let token = links.create("ada");
    assert_eq!(links.redeem("wrong"), None);
    assert_eq!(links.redeem(&token), Some("ada".into()));
    assert_eq!(links.redeem(&token), None);
}

#[test]
fn a_new_link_replaces_the_old_one() {
    let (mut links, _) = setup();
    let (old, bob, new) = (links.create("ada"), links.create("bob"), links.create("ada"));
    assert_eq!(links.redeem(&old), None);
    assert_eq!(links.redeem(&new), Some("ada".into()));
    assert_eq!(links.redeem(&bob), Some("bob".into()));
}

#[test]
fn a_link_lives_for_15_minutes() {
    let (mut links, clock) = setup();
    let token = links.create("ada");
    clock.forward(VALID_FOR - SECOND);
    assert_eq!(links.redeem(&token), Some("ada".into()), "14:59 is fine");

    let token = links.create("ada");
    clock.forward(VALID_FOR);
    assert_eq!(links.redeem(&token), None, "15:00 is too late");
}

#[test]
fn a_clock_that_was_set_back_is_no_problem() {
    let (mut links, clock) = setup();
    let token = links.create("ada");
    clock.0.set(clock.now() - SECOND * 3600);
    assert_eq!(links.redeem(&token), Some("ada".into()));
}

#[test]
fn clean_up_removes_only_old_links() {
    let (mut links, clock) = setup();
    links.create("ada");
    clock.forward(VALID_FOR - SECOND);
    let token = links.create("bob");
    assert_eq!(links.clean_up(), 0);
    clock.forward(SECOND);
    assert_eq!(links.clean_up(), 1, "the link of ada is exactly 15 minutes old");
    assert_eq!(links.redeem(&token), Some("bob".into()));
}

#[test]
fn the_real_parts_fit_too() {
    let mut links = PasswordLinks::new(SystemClock, RandomTokens);
    let token = links.create("ada");
    assert_eq!(links.redeem(&token), Some("ada".into()));
}
