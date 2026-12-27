// redb_store: Project: a store on a real engine (one possible solution)

use std::path::Path;

use redb::{Database, ReadableDatabase, ReadableTable, Table, TableDefinition};

/// id -> (customer, status, cents)
pub const ORDERS: TableDefinition<u64, (&str, &str, u64)> = TableDefinition::new("orders");
/// (status, id) -> nothing
pub const BY_STATUS: TableDefinition<(&str, u64), ()> = TableDefinition::new("orders_by_status");

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u64,
    pub customer: String,
    pub status: String,
    pub cents: u64,
}

impl Order {
    fn new(id: u64, (customer, status, cents): (&str, &str, u64)) -> Order {
        Order { id, customer: customer.to_string(), status: status.to_string(), cents }
    }
}

pub struct Store {
    pub db: Database,
}

/// The only place that writes, so the two tables can't drift apart.
fn write_order(
    orders: &mut Table<u64, (&'static str, &'static str, u64)>,
    index: &mut Table<(&'static str, u64), ()>,
    order: &Order,
) -> Result<(), redb::Error> {
    let new = (order.customer.as_str(), order.status.as_str(), order.cents);
    // `insert` returns the old order. Its place in the index has to go first:
    // if the status is the same, the next line puts it back.
    if let Some(old) = orders.insert(order.id, new)? {
        index.remove((old.value().1, order.id))?;
    }
    index.insert((order.status.as_str(), order.id), ())?;
    Ok(())
}

impl Store {
    pub fn open(path: &Path) -> Result<Store, redb::Error> {
        let db = Database::create(path)?;
        // Opening a table for writing creates it. Readers need it to exist.
        let tx = db.begin_write()?;
        tx.open_table(ORDERS)?;
        tx.open_table(BY_STATUS)?;
        tx.commit()?;
        Ok(Store { db })
    }

    /// Stores all orders in one transaction. An order with a known id replaces
    /// the old one.
    pub fn put_all(&self, orders: &[Order]) -> Result<(), redb::Error> {
        // One commit for all is also much faster: each commit waits for the disk.
        let tx = self.db.begin_write()?;
        {
            let (mut table, mut index) = (tx.open_table(ORDERS)?, tx.open_table(BY_STATUS)?);
            for order in orders {
                write_order(&mut table, &mut index, order)?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn get(&self, id: u64) -> Result<Option<Order>, redb::Error> {
        let table = self.db.begin_read()?.open_table(ORDERS)?;
        let found = table.get(id)?;
        Ok(found.map(|guard| Order::new(id, guard.value())))
    }

    /// Changes the status from `from` to `to`. Returns false, and changes
    /// nothing, if there is no such order or its status isn't `from`.
    pub fn change_status(&self, id: u64, from: &str, to: &str) -> Result<bool, redb::Error> {
        // Read and write in the same transaction. redb allows one writer at a
        // time, so nobody can change the order in between.
        let tx = self.db.begin_write()?;
        {
            let (mut table, mut index) = (tx.open_table(ORDERS)?, tx.open_table(BY_STATUS)?);
            let order = table.get(id)?.map(|guard| Order::new(id, guard.value()));
            let Some(mut order) = order.filter(|o| o.status == from) else {
                return Ok(false); // dropping the transaction undoes it
            };
            order.status = to.to_string();
            write_order(&mut table, &mut index, &order)?;
        }
        tx.commit()?;
        Ok(true)
    }

    /// Returns a page of ids with this status in ascending order: at most
    /// `limit`, and only ids larger than `after`. For the first page, `after`
    /// is `None`.
    pub fn ids_with_status(&self, status: &str, after: Option<u64>, limit: usize) -> Result<Vec<u64>, redb::Error> {
        let first = match after {
            None => 0,
            Some(u64::MAX) => return Ok(vec![]),
            Some(id) => id + 1,
        };
        let index = self.db.begin_read()?.open_table(BY_STATUS)?;
        // The keys are sorted by status and then by id. So a page is one short
        // walk through the tree, also for the thousandth page.
        let page = index.range((status, first)..=(status, u64::MAX))?.take(limit);
        page.map(|entry| Ok(entry?.0.value().1)).collect()
    }
}
