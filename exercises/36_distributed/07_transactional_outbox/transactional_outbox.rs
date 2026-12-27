// transactional_outbox: The order nobody heard of
//
// A shop saves an order in its database and tells the warehouse with a message.
// Those are two systems, and there is a moment between the two writes:
//
//     save order, CRASH                 the warehouse never hears of it
//     send message, saving fails        the warehouse sends goods nobody ordered
//
// No order of the two lines is safe. The usual answer is the outbox: write the
// message into a table of the same database, in the same transaction as the
// order. A background job, the relay, reads the table and sends the messages.
// It can crash after sending and before marking the row, so some messages are
// sent twice. The receiver has to remember which ones it has handled.
//
// YOUR TASK: this code loses orders and counts others twice. Repair the three
// functions:
//
// 1. `place_order` stores the order and its message together or not at all. It
//    works also while the broker is down.
// 2. `relay` sends the waiting messages, oldest first, and stops at the first
//    error. Returns how many it sent.
// 3. `Warehouse::handle` changes the stock once per message, however often the
//    message arrives. If the change fails, the message is not handled, and a
//    later attempt must work.
//
// Check it:  cargo run -- check transactional_outbox
// Stuck?     cargo run -- hint transactional_outbox

use rusqlite::{Connection, params};

pub const SHOP_SCHEMA: &str = "
    CREATE TABLE orders (id INTEGER PRIMARY KEY, item TEXT NOT NULL, amount INTEGER NOT NULL CHECK (amount > 0));
    CREATE TABLE outbox (id INTEGER PRIMARY KEY, item TEXT NOT NULL, amount INTEGER NOT NULL, sent INTEGER NOT NULL DEFAULT 0);
";
pub const WAREHOUSE_SCHEMA: &str = "
    CREATE TABLE stock (item TEXT PRIMARY KEY, amount INTEGER NOT NULL CHECK (amount >= 0));
    CREATE TABLE inbox (message_id INTEGER PRIMARY KEY);
";

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub id: i64,
    pub item: String,
    pub amount: i64,
}

#[derive(Debug, PartialEq)]
pub struct BrokerDown;

pub trait Broker {
    fn publish(&mut self, message: &Message) -> Result<(), BrokerDown>;
}

/// Stores an order. Returns its id.
pub fn place_order(
    conn: &mut Connection,
    broker: &mut dyn Broker,
    item: &str,
    amount: i64,
) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO orders (item, amount) VALUES (?1, ?2)",
        params![item, amount],
    )?;
    let id = conn.last_insert_rowid();
    let message = Message {
        id,
        item: item.to_string(),
        amount,
    };
    if broker.publish(&message).is_err() {
        eprintln!("order {id}: the broker is down");
    }
    Ok(id)
}

/// Sends the messages that wait in the outbox. Runs every second or so.
pub fn relay(conn: &mut Connection, broker: &mut dyn Broker) -> rusqlite::Result<usize> {
    let mut query = conn.prepare("SELECT id, item, amount FROM outbox WHERE sent = 0")?;
    let waiting = query
        .query_map([], |row| {
            Ok(Message {
                id: row.get(0)?,
                item: row.get(1)?,
                amount: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut sent = 0;
    for message in waiting {
        conn.execute("UPDATE outbox SET sent = 1 WHERE id = ?1", [message.id])?;
        if broker.publish(&message).is_ok() {
            sent += 1;
        }
    }
    Ok(sent)
}

pub struct Warehouse {
    pub conn: Connection,
}

impl Warehouse {
    /// Takes the goods of an order out of the stock. Fails if there are not
    /// enough.
    pub fn handle(&mut self, message: &Message) -> rusqlite::Result<()> {
        let known = self
            .conn
            .execute("INSERT OR IGNORE INTO inbox VALUES (?1)", [message.id])?
            == 0;
        println!("message {} is known: {known}", message.id);
        self.conn.execute(
            "UPDATE stock SET amount = amount - ?2 WHERE item = ?1",
            params![message.item, message.amount],
        )?;
        Ok(())
    }
}
