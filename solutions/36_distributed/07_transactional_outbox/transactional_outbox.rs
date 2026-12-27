// transactional_outbox: The order nobody heard of (one possible solution)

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
    _broker: &mut dyn Broker, // not needed any more, and a real change would remove it
    item: &str,
    amount: i64,
) -> rusqlite::Result<i64> {
    // If anything returns early, dropping `tx` rolls everything back.
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO orders (item, amount) VALUES (?1, ?2)",
        params![item, amount],
    )?;
    let id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO outbox (item, amount) VALUES (?1, ?2)",
        params![item, amount],
    )?;
    tx.commit()?;
    Ok(id)
}

/// Sends the messages that wait in the outbox. Runs every second or so.
pub fn relay(conn: &mut Connection, broker: &mut dyn Broker) -> rusqlite::Result<usize> {
    let mut query =
        conn.prepare("SELECT id, item, amount FROM outbox WHERE sent = 0 ORDER BY id")?;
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
        if broker.publish(&message).is_err() {
            break; // the next one must not overtake this one
        }
        // Publish first. A crash right here sends the message twice, which the
        // receiver can repair. The other order could lose it.
        conn.execute("UPDATE outbox SET sent = 1 WHERE id = ?1", [message.id])?;
        sent += 1;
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
        // One transaction for both: if the stock can't change, the message
        // must stay unknown, so that it is handled when it comes again.
        let tx = self.conn.transaction()?;
        let is_new = tx.execute("INSERT OR IGNORE INTO inbox VALUES (?1)", [message.id])? == 1;
        if is_new {
            tx.execute(
                "UPDATE stock SET amount = amount - ?2 WHERE item = ?1",
                params![message.item, message.amount],
            )?;
        }
        tx.commit()
    }
}
