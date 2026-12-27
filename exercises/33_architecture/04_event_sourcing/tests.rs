use event_sourcing::{Account, Command, Event, EventStore, MAX_WITHDRAWAL, Refused};

fn opened() -> Event {
    Event::Opened { owner: "Ada".into() }
}

fn open() -> Command {
    Command::Open { owner: "Ada".into() }
}

#[test]
fn replay_builds_the_state() {
    let account = Account::replay(&[opened(), Event::Deposited { cents: 100 }, Event::Withdrawn { cents: 30 }]);
    assert_eq!(account, Account { owner: Some("Ada".into()), closed: false, balance: 70, version: 3 });
    assert_eq!(Account::replay(&[]), Account::default());
}

#[test]
fn old_events_load_even_if_the_rules_have_changed() {
    // From a time without the limit, and with an account that could be overdrawn.
    let account = Account::replay(&[opened(), Event::Withdrawn { cents: MAX_WITHDRAWAL + 1 }]);
    assert_eq!(account.balance, -MAX_WITHDRAWAL - 1, "it has happened, so `apply` must not refuse it");
}

#[test]
fn decide_knows_the_rules() {
    let account = Account::replay(&[opened(), Event::Deposited { cents: 200_000 }]);
    let before = account.clone();
    assert_eq!(account.decide(open()), Err(Refused::AlreadyOpen));
    assert_eq!(account.decide(Command::Deposit { cents: 0 }), Err(Refused::BadAmount));
    assert_eq!(account.decide(Command::Withdraw { cents: -5 }), Err(Refused::BadAmount), "a negative withdrawal would create money");
    assert_eq!(account.decide(Command::Withdraw { cents: MAX_WITHDRAWAL + 1 }), Err(Refused::TooMuchAtOnce));
    assert_eq!(account.decide(Command::Withdraw { cents: MAX_WITHDRAWAL }), Ok(vec![Event::Withdrawn { cents: MAX_WITHDRAWAL }]));
    assert_eq!(account, before, "decide changes nothing");

    let poor = Account::replay(&[opened(), Event::Deposited { cents: 10 }]);
    assert_eq!(poor.decide(Command::Withdraw { cents: 11 }), Err(Refused::NotEnoughMoney));
    assert!(poor.decide(Command::Withdraw { cents: 10 }).is_ok());
}

#[test]
fn an_account_must_be_open() {
    let closed = Account::replay(&[opened(), Event::Closed]);
    for account in [Account::default(), closed.clone()] {
        assert_eq!(account.decide(Command::Deposit { cents: 5 }), Err(Refused::NotOpen));
        assert_eq!(account.decide(Command::Deposit { cents: -5 }), Err(Refused::NotOpen), "NotOpen is checked before BadAmount");
        assert_eq!(account.decide(Command::Close), Err(Refused::NotOpen));
    }
    assert_eq!(closed.decide(open()), Err(Refused::NotOpen), "a closed account stays closed");
}

#[test]
fn closing_pays_out_the_rest() {
    let rich = Account::replay(&[opened(), Event::Deposited { cents: 500_000 }]);
    assert_eq!(rich.decide(Command::Close), Ok(vec![Event::Withdrawn { cents: 500_000 }, Event::Closed]));
    assert_eq!(Account::replay(&[opened()]).decide(Command::Close), Ok(vec![Event::Closed]), "there is nothing to pay out");
}

#[test]
fn the_store_keeps_every_event() {
    let mut store = EventStore::default();
    store.handle(1, open()).unwrap();
    store.handle(1, Command::Deposit { cents: 100 }).unwrap();
    assert_eq!(store.handle(1, Command::Withdraw { cents: 101 }), Err(Refused::NotEnoughMoney));
    let account = store.handle(1, Command::Close).unwrap();
    assert_eq!((account.balance, account.closed, account.version), (0, true, 4), "handle returns the state after the new events");
    let events = [opened(), Event::Deposited { cents: 100 }, Event::Withdrawn { cents: 100 }, Event::Closed];
    assert_eq!(store.load(1), events);
    assert!(store.load(2).is_empty());
}

#[test]
fn a_decision_on_old_data_is_a_conflict() {
    let mut store = EventStore::default();
    store.append(1, 0, vec![opened(), Event::Deposited { cents: 100 }]).unwrap();
    // Two cash machines load the account at the same time. Both see 100.
    let seen = Account::replay(store.load(1));
    let first = seen.decide(Command::Withdraw { cents: 80 }).unwrap();
    let second = seen.decide(Command::Withdraw { cents: 80 }).unwrap();
    assert_eq!(store.append(1, seen.version, first), Ok(()));
    assert_eq!(store.append(1, seen.version, second), Err(Refused::Conflict));
    assert_eq!(Account::replay(store.load(1)).balance, 20);
}
