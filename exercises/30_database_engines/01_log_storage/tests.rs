use std::fs;
use std::path::PathBuf;

use log_storage::LogStore;
use tempfile::TempDir;

fn place() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("data.log");
    (dir, path)
}

fn get(store: &mut LogStore, key: &str) -> Option<String> {
    store.get(key).unwrap().map(|v| String::from_utf8(v).unwrap())
}

#[test]
fn stores_and_finds() {
    let (_dir, path) = place();
    let mut s = LogStore::open(&path).unwrap();
    s.set("city", b"Oslo").unwrap();
    s.set("land", b"Norway").unwrap();
    assert_eq!(get(&mut s, "city").as_deref(), Some("Oslo"));
    s.set("city", b"Bergen").unwrap(); // a write after a read
    assert_eq!(get(&mut s, "city").as_deref(), Some("Bergen"));
    assert_eq!(get(&mut s, "land").as_deref(), Some("Norway"), "a write after a read must go to the end of the file");
    assert_eq!(get(&mut s, "nothing"), None);
    assert_eq!(s.len(), 2);
}

#[test]
fn the_file_has_the_documented_format() {
    let (_dir, path) = place();
    let mut s = LogStore::open(&path).unwrap();
    s.set("ab", b"xyz").unwrap();
    assert!(s.remove("ab").unwrap());
    assert_eq!(fs::read(&path).unwrap(), b"\x02\0\0\0\x03\0\0\0abxyz\x02\0\0\0\xff\xff\xff\xffab");
}

#[test]
fn everything_is_there_after_opening_again() {
    let (_dir, path) = place();
    let mut s = LogStore::open(&path).unwrap();
    s.set("a", b"old").unwrap();
    s.set("b", b"stays").unwrap();
    s.set("a", b"new").unwrap();
    s.set("c", b"goes").unwrap();
    s.remove("c").unwrap();
    drop(s);
    for _ in 0..2 {
        let mut s = LogStore::open(&path).unwrap();
        assert_eq!(get(&mut s, "a").as_deref(), Some("new"), "the newest record counts");
        assert_eq!(get(&mut s, "b").as_deref(), Some("stays"));
        assert_eq!(get(&mut s, "c"), None, "the tombstone comes later than the value");
        assert_eq!(s.len(), 2);
        s.set("a", b"new").unwrap(); // must go behind the old records
    }
}

#[test]
fn an_empty_value_is_not_a_removed_one() {
    let (_dir, path) = place();
    LogStore::open(&path).unwrap().set("empty", b"").unwrap();
    assert_eq!(get(&mut LogStore::open(&path).unwrap(), "empty").as_deref(), Some(""));
}

#[test]
fn removing_nothing_writes_nothing() {
    let (_dir, path) = place();
    let mut s = LogStore::open(&path).unwrap();
    assert!(!s.remove("ghost").unwrap());
    assert_eq!(fs::metadata(&path).unwrap().len(), 0);
    s.set("a", b"1").unwrap();
    assert!(s.remove("a").unwrap());
    assert!(!s.remove("a").unwrap(), "it is already removed");
}

#[test]
fn compacting_frees_space_and_loses_nothing() {
    let (_dir, path) = place();
    let mut s = LogStore::open(&path).unwrap();
    for round in 0..100 {
        for key in ["a", "b", "c"] {
            s.set(key, format!("{key}{round}").as_bytes()).unwrap();
        }
    }
    s.remove("c").unwrap();
    s.compact().unwrap();
    assert_eq!(fs::metadata(&path).unwrap().len(), 2 * (8 + 1 + 3), "two records of 12 bytes are enough");
    assert_eq!(get(&mut s, "a").as_deref(), Some("a99"));

    s.set("d", b"later").unwrap(); // the store must use the new file now
    drop(s);
    let mut s = LogStore::open(&path).unwrap();
    assert_eq!(get(&mut s, "b").as_deref(), Some("b99"));
    assert_eq!(get(&mut s, "c"), None);
    assert_eq!(get(&mut s, "d").as_deref(), Some("later"), "written after compacting, and gone after a restart");
}

#[test]
fn compacting_twice_and_compacting_nothing() {
    let (dir, path) = place();
    let mut s = LogStore::open(&path).unwrap();
    s.compact().unwrap();
    s.set("a", b"1").unwrap();
    s.remove("a").unwrap();
    s.set("b", b"2").unwrap();
    s.compact().unwrap();
    s.compact().unwrap();
    assert_eq!((get(&mut s, "a"), get(&mut s, "b").as_deref()), (None, Some("2")));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1, "no temporary files may stay");
}
