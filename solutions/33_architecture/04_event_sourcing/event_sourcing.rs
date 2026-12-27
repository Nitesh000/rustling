// event_sourcing: Store what happened (one possible solution)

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
        let is_open = self.owner.is_some() && !self.closed;
        match command {
            // A closed account has an owner too, so it can't be opened again.
            Command::Open { .. } if is_open => Err(Refused::AlreadyOpen),
            Command::Open { .. } if self.closed => Err(Refused::NotOpen),
            Command::Open { owner } => Ok(vec![Event::Opened { owner }]),
            _ if !is_open => Err(Refused::NotOpen),
            Command::Deposit { cents } | Command::Withdraw { cents } if cents <= 0 => Err(Refused::BadAmount),
            Command::Deposit { cents } => Ok(vec![Event::Deposited { cents }]),
            Command::Withdraw { cents } if cents > MAX_WITHDRAWAL => Err(Refused::TooMuchAtOnce),
            Command::Withdraw { cents } if cents > self.balance => Err(Refused::NotEnoughMoney),
            Command::Withdraw { cents } => Ok(vec![Event::Withdrawn { cents }]),
            // One command, two events. They are stored together or not at all.
            Command::Close if self.balance > 0 => Ok(vec![Event::Withdrawn { cents: self.balance }, Event::Closed]),
            Command::Close => Ok(vec![Event::Closed]),
        }
    }

    // No Result and no `if`: this is history, and nobody can refuse history.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::Opened { owner } => self.owner = Some(owner.clone()),
            Event::Deposited { cents } => self.balance += cents,
            Event::Withdrawn { cents } => self.balance -= cents,
            Event::Closed => self.closed = true,
        }
        self.version += 1;
    }

    /// The state after all of these events.
    pub fn replay(events: &[Event]) -> Self {
        let mut account = Account::default();
        for event in events {
            account.apply(event);
        }
        account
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
        self.streams.get(&account).map_or(&[], Vec::as_slice)
    }

    /// Adds events. `expected` is the version on which the decision was based.
    /// If the list is longer by now, the decision is worthless: `Conflict`.
    pub fn append(&mut self, account: u32, expected: usize, events: Vec<Event>) -> Result<(), Refused> {
        // In a database this is a unique index on (account, version).
        if self.load(account).len() != expected {
            return Err(Refused::Conflict);
        }
        self.streams.entry(account).or_default().extend(events);
        Ok(())
    }

    /// Loads the account, decides, and stores the result.
    pub fn handle(&mut self, account: u32, command: Command) -> Result<Account, Refused> {
        let mut state = Account::replay(self.load(account));
        let events = state.decide(command)?;
        let expected = state.version;
        for event in &events {
            state.apply(event);
        }
        self.append(account, expected, events)?;
        Ok(state)
    }
}
