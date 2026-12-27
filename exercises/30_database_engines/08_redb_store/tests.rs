use std::collections::BTreeSet;
use std::thread;

use redb::{ReadableDatabase, ReadableTable};
use redb_store::{BY_STATUS, ORDERS, Order, Store};
use tempfile::TempDir;

fn order(id: u64, status: &str) -> Order {
    Order { id, customer: format!("customer {id}"), status: status.into(), cents: id % 1000 * 100 }
}

fn store(orders: &[Order]) -> (TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("shop.redb")).unwrap();
    store.put_all(orders).unwrap();
    (dir, store)
}

/// The index must have exactly one entry for each order.
fn check_index(store: &Store) {
    let tx = store.db.begin_read().unwrap();
    let orders = tx.open_table(ORDERS).unwrap();
    let index = tx.open_table(BY_STATUS).unwrap();
    let expected: BTreeSet<(String, u64)> =
        orders.iter().unwrap().map(|e| e.unwrap()).map(|(k, v)| (v.value().1.to_string(), k.value())).collect();
    let found: BTreeSet<(String, u64)> =
        index.iter().unwrap().map(|e| e.unwrap().0).map(|k| (k.value().0.to_string(), k.value().1)).collect();
    assert_eq!(found, expected, "the index (left) doesn't fit the orders (right)");
}

#[test]
fn orders_can_be_read() {
    let (_dir, s) = store(&[order(1, "new"), order(2, "paid")]);
    assert_eq!(s.get(2).unwrap(), Some(order(2, "paid")));
    assert_eq!(s.get(3).unwrap(), None);
    check_index(&s);
}

#[test]
fn replacing_an_order_moves_it_in_the_index() {
    let (_dir, s) = store(&[order(1, "new"), order(2, "new")]);
    s.put_all(&[order(1, "paid"), Order { cents: 7, ..order(2, "new") }]).unwrap();
    check_index(&s);
    assert_eq!(s.ids_with_status("new", None, 10).unwrap(), [2], "order 1 is paid now");
    assert_eq!(s.get(2).unwrap().unwrap().cents, 7);
    // The same id twice in one call: the last one counts.
    s.put_all(&[order(5, "new"), order(5, "sent")]).unwrap();
    check_index(&s);
}

#[test]
fn the_status_changes_only_from_the_expected_one() {
    let (_dir, s) = store(&[order(1, "new")]);
    assert!(s.change_status(1, "new", "paid").unwrap());
    assert_eq!(s.get(1).unwrap(), Some(order(1, "paid")), "everything else stays the same");
    assert!(!s.change_status(1, "new", "paid").unwrap(), "it is already paid");
    assert!(!s.change_status(9, "new", "paid").unwrap(), "there is no order 9");
    assert!(s.change_status(1, "paid", "paid").unwrap());
    check_index(&s);
}

#[test]
fn pages() {
    let mut orders: Vec<Order> = (0..25).map(|id| order(id, "new")).collect();
    orders.push(order(300, "new")); // a wrong key type would sort 300 before 5
    orders.extend([order(100, "neu"), order(101, "newer"), order(u64::MAX, "new")]);
    let (_dir, s) = store(&orders);

    let (mut all, mut after) = (vec![], None);
    loop {
        let page = s.ids_with_status("new", after, 10).unwrap();
        assert!(page.len() <= 10);
        let Some(&last) = page.last() else { break };
        all.extend(page);
        after = Some(last);
        assert!(all.len() < 100, "the pages repeat: {all:?}");
    }
    let expected: Vec<u64> = (0..25).chain([300, u64::MAX]).collect();
    assert_eq!(all, expected, "each order once. \"neu\" and \"newer\" are other statuses");
    assert_eq!(s.ids_with_status("lost", None, 10).unwrap(), [0; 0]);
}

#[test]
fn only_one_can_win() {
    let (_dir, s) = store(&[order(1, "new")]);
    let wins = thread::scope(|scope| {
        let workers: Vec<_> = (0..4).map(|_| scope.spawn(|| s.change_status(1, "new", "paid").unwrap())).collect();
        workers.into_iter().map(|w| w.join().unwrap()).filter(|&won| won).count()
    });
    assert_eq!(wins, 1, "four threads tried to take the payment");
    check_index(&s);
}

#[test]
fn everything_survives_a_restart() {
    let (dir, s) = store(&[order(1, "new"), order(2, "new")]);
    s.change_status(2, "new", "paid").unwrap();
    drop(s);
    let s = Store::open(&dir.path().join("shop.redb")).unwrap();
    assert_eq!(s.ids_with_status("paid", None, 5).unwrap(), [2]);
    check_index(&s);
}
