// event_sourcing: Store what happened
//
// Most programs store the current state: "balance 70". A bank also has to know
// why. With event sourcing you store only the events, and never change them:
//
//     Opened, Deposited(100), Withdrawn(30)      ->  balance 70
//
// Two functions do the work, and it is important not to mix them up:
//
//   decide(state, command) -> events or an error     may say no, changes nothing
//   apply(state, event)                              changes the state, never
//                                                    says no: it HAS happened
//
// The rules change over the years. Old events that would be against today's
// rules must still load. So no rule belongs into `apply`.
//
// YOUR TASK: write `decide`, `apply` and the event store. Two people who work
// with the same account at the same time must not overwrite each other.
//
// Check it:  cargo run -- check event_sourcing
// Stuck?     cargo run -- hint event_sourcing

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Opened { owner: String },
    Deposited { cents: i64 },
    Withdrawn { cents: i64 },
    Closed,
}

#[derive(Debug, Clone)]
pub enum Command {
    Open { owner: String },
    Deposit { cents: i64 },
    Withdraw { cents: i64 },
    /// Pays out what is left and closes the account.
    Close,
}

#[derive(Debug, PartialEq)]
pub enum Refused {
    AlreadyOpen,
    /// Never opened, or closed again. A closed account stays closed.
    NotOpen,
    /// Amounts have to be more than 0.
    BadAmount,
    /// Since this year: at most `MAX_WITHDRAWAL` at once. This doesn't matter
    /// for the last payment when an account is closed.
    TooMuchAtOnce,
    NotEnoughMoney,
    /// Somebody else has changed the account since it was loaded.
    Conflict,
}

pub const MAX_WITHDRAWAL: i64 = 100_000;

/// What we know after some events.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Account {
    pub owner: Option<String>,
    pub closed: bool,
    pub balance: i64,
    /// The number of events so far.
    pub version: usize,
}

impl Account {
    pub fn decide(&self, command: Command) -> Result<Vec<Event>, Refused> {
        // TODO: check in the order of `Refused`.
        todo!("decide {command:?} for {self:?}")
    }

    pub fn apply(&mut self, event: &Event) {
        // TODO
        todo!("apply {event:?}")
    }

    /// The state after all of these events.
    pub fn replay(events: &[Event]) -> Self {
        // TODO
        todo!("replay {} events", events.len())
    }
}

/// One list of events for each account. In real life this is a database.
#[derive(Default)]
pub struct EventStore {
    streams: HashMap<u32, Vec<Event>>,
}

impl EventStore {
    /// Empty for an unknown account.
    pub fn load(&self, account: u32) -> &[Event] {
        // TODO
        todo!("load {account} of {}", self.streams.len())
    }

    /// Adds events. `expected` is the version on which the decision was based.
    /// If the list is longer by now, the decision is worthless: `Conflict`.
    pub fn append(&mut self, account: u32, expected: usize, events: Vec<Event>) -> Result<(), Refused> {
        // TODO
        todo!("append {events:?} to {account} at {expected}")
    }

    /// Loads the account, decides, and stores the result.
    pub fn handle(&mut self, account: u32, command: Command) -> Result<Account, Refused> {
        // TODO: return the new state.
        todo!("handle {command:?} for {account}")
    }
}
