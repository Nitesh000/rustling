use std::thread;

use mvcc::{Conflict, Db};

/// Commits one value.
fn put(db: &Db, key: &str, value: &str) {
    let mut t = db.begin();
    t.set(key, value);
    t.commit().unwrap();
}

fn get(db: &Db, key: &str) -> Option<String> {
    db.begin().get(key)
}

fn conflict(key: &str) -> Result<(), Conflict> {
    Err(Conflict { key: key.into() })
}

#[test]
fn committed_values_can_be_read() {
    let db = Db::default();
    assert_eq!(get(&db, "a"), None);
    put(&db, "a", "1");
    put(&db, "a", "2");
    assert_eq!(get(&db, "a").as_deref(), Some("2"));
}

#[test]
fn a_transaction_sees_its_own_writes_and_nobody_else_does() {
    let db = Db::default();
    put(&db, "a", "1");
    put(&db, "b", "1");
    let mut t = db.begin();
    t.set("a", "2");
    t.remove("b");
    assert_eq!((t.get("a").as_deref(), t.get("b")), (Some("2"), None), "own writes, also own removals");
    assert_eq!(get(&db, "a").as_deref(), Some("1"), "nobody may see changes that aren't committed");
    drop(t);
    assert_eq!(get(&db, "b").as_deref(), Some("1"), "without `commit`, nothing happens");
}

#[test]
fn a_snapshot_never_changes() {
    let db = Db::default();
    put(&db, "a", "1");
    put(&db, "gone", "1");
    let report = db.begin();
    put(&db, "a", "2");
    put(&db, "new", "2");
    let mut t = db.begin();
    t.remove("gone");
    t.commit().unwrap();
    assert_eq!(report.get("a").as_deref(), Some("1"));
    assert_eq!(report.get("gone").as_deref(), Some("1"));
    assert_eq!(report.get("new"), None);
    assert_eq!(get(&db, "gone"), None);
    assert_eq!(report.commit(), Ok(()), "a transaction that only reads never fails");
}

#[test]
fn the_second_writer_gets_a_conflict() {
    let db = Db::default();
    put(&db, "stock", "10");
    let (mut a, mut b) = (db.begin(), db.begin());
    a.set("stock", "9");
    b.set("stock", "8");
    b.set("another", "x");
    assert_eq!(a.commit(), Ok(()));
    assert_eq!(b.commit(), conflict("stock"), "b has calculated with the old value");
    assert_eq!(get(&db, "stock").as_deref(), Some("9"));
    assert_eq!(get(&db, "another"), None, "a failed transaction must not leave anything behind");
}

#[test]
fn new_and_removed_keys_can_conflict_too() {
    let db = Db::default();
    let (mut a, mut b) = (db.begin(), db.begin());
    a.set("name", "ada");
    b.set("name", "bo");
    a.commit().unwrap();
    assert_eq!(b.commit(), conflict("name"), "both wanted to create the same key");

    let (mut a, mut b) = (db.begin(), db.begin());
    a.remove("name");
    b.set("name", "cy");
    a.commit().unwrap();
    assert_eq!(b.commit(), conflict("name"));
}

#[test]
fn different_keys_do_not_conflict() {
    let db = Db::default();
    let (mut a, mut b) = (db.begin(), db.begin());
    a.set("x", "1");
    b.set("y", "1");
    assert_eq!((a.commit(), b.commit()), (Ok(()), Ok(())));
}

#[test]
fn vacuum_keeps_what_somebody_can_see() {
    let db = Db::default();
    for i in 0..5 {
        put(&db, "a", &i.to_string());
    }
    let old = db.begin(); // sees 4
    for i in 5..10 {
        put(&db, "a", &i.to_string());
    }
    db.vacuum();
    assert_eq!(old.get("a").as_deref(), Some("4"), "an active transaction still needs this version");
    assert_eq!(get(&db, "a").as_deref(), Some("9"));
    assert_eq!(db.versions(), 6, "the versions 0 to 3 can go, 4 to 9 stay");
    drop(old);
    db.vacuum();
    assert_eq!(db.versions(), 1, "now only the newest version is needed");
    assert_eq!(get(&db, "a").as_deref(), Some("9"));
}

#[test]
fn vacuum_removes_tombstones() {
    let db = Db::default();
    put(&db, "a", "1");
    let old = db.begin();
    let mut t = db.begin();
    t.remove("a");
    t.commit().unwrap();
    db.vacuum();
    assert_eq!((old.get("a").as_deref(), get(&db, "a")), (Some("1"), None), "the tombstone is still needed");
    drop(old);
    db.vacuum();
    assert_eq!(db.versions(), 0);
    assert_eq!(get(&db, "a"), None);
}

#[test]
fn counting_with_retries_loses_nothing() {
    let db = Db::default();
    put(&db, "n", "0");
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..50 {
                    loop {
                        let mut t = db.begin();
                        let n: u32 = t.get("n").unwrap().parse().unwrap();
                        t.set("n", &(n + 1).to_string());
                        if t.commit().is_ok() {
                            break;
                        }
                    }
                }
            });
        }
    });
    assert_eq!(get(&db, "n").as_deref(), Some("200"), "check and store under one lock");
}
