use rusqlite::Connection;
use std::panic::{AssertUnwindSafe, catch_unwind};
use transactional_outbox::*;

fn shop() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(SHOP_SCHEMA).unwrap();
    conn
}

fn warehouse(cups: i64) -> Warehouse {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(WAREHOUSE_SCHEMA).unwrap();
    conn.execute("INSERT INTO stock VALUES ('cup', ?1)", [cups])
        .unwrap();
    Warehouse { conn }
}

fn number(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

#[derive(Default)]
struct FakeBroker {
    sent: Vec<Message>,
    /// The attempts with these numbers fail, counted from 1.
    fails: Vec<usize>,
    /// The process dies right after this attempt has reached the broker.
    dies_after: Option<usize>,
    attempts: usize,
}

impl Broker for FakeBroker {
    fn publish(&mut self, message: &Message) -> Result<(), BrokerDown> {
        self.attempts += 1;
        if self.fails.contains(&self.attempts) {
            return Err(BrokerDown);
        }
        self.sent.push(message.clone());
        assert_ne!(
            self.dies_after,
            Some(self.attempts),
            "a crash that is part of the test"
        );
        Ok(())
    }
}

fn amounts(broker: &FakeBroker) -> Vec<i64> {
    broker.sent.iter().map(|m| m.amount).collect()
}

fn order(conn: &mut Connection, amount: i64) {
    place_order(conn, &mut FakeBroker::default(), "cup", amount).unwrap();
}

#[test]
fn an_order_reaches_the_broker_once() {
    let (mut conn, mut broker) = (shop(), FakeBroker::default());
    assert_eq!(place_order(&mut conn, &mut broker, "cup", 3), Ok(1));
    assert!(
        broker.sent.is_empty(),
        "place_order talks to the broker, and a crash in between loses the message"
    );
    assert_eq!(relay(&mut conn, &mut broker), Ok(1));
    assert_eq!(
        (broker.sent[0].item.as_str(), broker.sent[0].amount),
        ("cup", 3)
    );
    assert_eq!(
        relay(&mut conn, &mut broker),
        Ok(0),
        "nothing is waiting any more"
    );
    assert_eq!(broker.sent.len(), 1);
}

#[test]
fn an_impossible_order_leaves_nothing_behind() {
    let mut conn = shop();
    let mut broker = FakeBroker::default();
    assert!(place_order(&mut conn, &mut broker, "cup", 0).is_err());
    assert_eq!(number(&conn, "SELECT count(*) FROM outbox"), 0);

    // Storing the message fails: then the order must go away as well.
    conn.execute_batch(
        "CREATE TRIGGER full BEFORE INSERT ON outbox BEGIN SELECT RAISE(ABORT, 'disk full'); END",
    )
    .unwrap();
    assert!(
        place_order(&mut conn, &mut broker, "cup", 1).is_err(),
        "the message could not be stored, so the order must fail"
    );
    assert_eq!(
        number(&conn, "SELECT count(*) FROM orders"),
        0,
        "an order without a message: the warehouse will never hear of it"
    );
}

#[test]
fn messages_survive_a_broken_broker_in_order() {
    let mut conn = shop();
    (1..=4).for_each(|n| order(&mut conn, n));
    let mut broker = FakeBroker {
        fails: vec![2, 3],
        ..Default::default()
    };
    assert_eq!(
        relay(&mut conn, &mut broker),
        Ok(1),
        "the second message fails, so the relay stops there"
    );
    assert_eq!(relay(&mut conn, &mut broker), Ok(0));
    assert_eq!(relay(&mut conn, &mut broker), Ok(3));
    assert_eq!(
        amounts(&broker),
        [1, 2, 3, 4],
        "nothing lost, nothing overtaken"
    );
}

#[test]
fn a_crash_of_the_relay_loses_nothing() {
    let mut conn = shop();
    (1..=3).for_each(|n| order(&mut conn, n));
    let mut broker = FakeBroker {
        dies_after: Some(2),
        ..Default::default()
    };
    let crash = catch_unwind(AssertUnwindSafe(|| relay(&mut conn, &mut broker)));
    assert!(crash.is_err());
    broker.dies_after = None;
    relay(&mut conn, &mut broker).unwrap();
    assert_eq!(
        amounts(&broker),
        [1, 2, 2, 3],
        "message 2 was sent, but not marked. Sending it twice is right, losing one is not"
    );
    assert_eq!(
        broker.sent[1].id, broker.sent[2].id,
        "with the same id, so that the receiver can recognize it"
    );
}

#[test]
fn the_warehouse_handles_each_message_once() {
    let mut w = warehouse(10);
    let message = Message {
        id: 1,
        item: "cup".into(),
        amount: 3,
    };
    for _ in 0..3 {
        w.handle(&message).unwrap();
    }
    assert_eq!(
        number(&w.conn, "SELECT amount FROM stock"),
        7,
        "one order took goods out several times"
    );
    w.handle(&Message { id: 2, ..message }).unwrap();
    assert_eq!(
        number(&w.conn, "SELECT amount FROM stock"),
        4,
        "the same goods in a new order"
    );
}

#[test]
fn a_failed_message_can_be_handled_later() {
    let mut w = warehouse(1);
    let message = Message {
        id: 1,
        item: "cup".into(),
        amount: 3,
    };
    assert!(w.handle(&message).is_err(), "there is only one cup");
    w.conn.execute("UPDATE stock SET amount = 20", []).unwrap();
    w.handle(&message).unwrap();
    assert_eq!(
        number(&w.conn, "SELECT amount FROM stock"),
        17,
        "the failed attempt was remembered as handled, so the order is lost"
    );
}
