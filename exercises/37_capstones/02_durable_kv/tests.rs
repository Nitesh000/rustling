use durable_kv::record::{CorruptRecord, Decoded, HEADER, Record, decode, encode};
use durable_kv::{Error, LOG, NEW_LOG, Store};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn set(key: &str, value: &[u8]) -> Record {
    Record::Set {
        key: key.into(),
        value: value.into(),
    }
}

#[test]
fn record_has_the_documented_format() {
    let payload = [1, 1, 0, 0, 0, b'k', b'v'];
    let mut want = vec![7, 0, 0, 0];
    want.extend(crc32fast::hash(&payload).to_le_bytes());
    want.extend(crc32fast::hash(&want).to_le_bytes());
    want.extend(payload);
    assert_eq!(encode(&set("k", b"v")), want);
}

#[test]
fn record_goes_there_and_back() {
    for record in [
        set("a", b"1"),
        set("", b""),
        set("schlüssel", &[0, 255, 10]),
        Record::Delete { key: "a".into() },
    ] {
        let mut bytes = encode(&record);
        let size = bytes.len();
        for cut in 0..size {
            assert_eq!(
                decode(&bytes[..cut]),
                Ok(Decoded::Incomplete),
                "{cut} of {size} bytes of {record:?}"
            );
        }
        bytes.extend(b"the next record");
        assert_eq!(decode(&bytes), Ok(Decoded::Record { record, size }));
    }
}

#[test]
fn record_notices_every_flipped_bit() {
    let good = encode(&set("key", b"value"));
    for bit in 0..good.len() * 8 {
        let mut bad = good.clone();
        bad[bit / 8] ^= 1 << (bit % 8);
        let want = if bit / 8 < HEADER {
            CorruptRecord::Header
        } else {
            CorruptRecord::Payload { size: good.len() }
        };
        assert_eq!(decode(&bad), Err(want), "bit {bit} is wrong");
    }
}

#[test]
fn record_with_a_good_checksum_and_nonsense_inside() {
    for payload in [
        &[][..],
        &[1],
        &[9, 0, 0, 0, 0],
        &[1, 200, 0, 0, 0, b'k'],
        &[1, 1, 0, 0, 0, 0xFF],
        &[1, 255, 255, 255, 255],
    ] {
        let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
        bytes.extend(crc32fast::hash(payload).to_le_bytes());
        bytes.extend(crc32fast::hash(&bytes).to_le_bytes());
        bytes.extend(payload);
        assert_eq!(
            decode(&bytes),
            Err(CorruptRecord::Payload { size: bytes.len() }),
            "{payload:?}"
        );
    }
}

fn open(dir: &TempDir) -> Store {
    Store::open(dir.path()).expect("the store opens")
}

fn content(store: &Store) -> Vec<(String, Vec<u8>)> {
    store
        .keys()
        .map(|k| (k.to_string(), store.get(k).unwrap().to_vec()))
        .collect()
}

#[test]
fn store_remembers_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    s.set("a", b"1").unwrap();
    s.set("b", b"2").unwrap();
    s.set("a", b"3").unwrap();
    assert!(s.delete("b").unwrap());
    let before = s.log_bytes();
    assert!(!s.delete("b").unwrap(), "it is already gone");
    assert_eq!(
        s.log_bytes(),
        before,
        "nothing changed, so nothing to write"
    );
    drop(s);
    let mut s = open(&dir);
    assert_eq!(content(&s), [("a".to_string(), b"3".to_vec())]);
    assert_eq!(s.log_bytes(), before);
    s.set("c", b"4").unwrap();
    drop(s);
    assert_eq!(
        open(&dir).keys().collect::<Vec<_>>(),
        ["a", "c"],
        "after a restart new records go to the end"
    );
}

#[test]
fn store_creates_its_directory() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new").join("deep");
    Store::open(&path).unwrap().set("a", b"1").unwrap();
    assert_eq!(Store::open(&path).unwrap().get("a"), Some(&b"1"[..]));
}

/// Writes k0, k1, k2 and returns the log and the positions where records end.
fn three_records(dir: &Path) -> (Vec<u8>, Vec<usize>) {
    let mut s = Store::open(dir).unwrap();
    let mut ends = vec![0];
    for i in 0..3 {
        s.set(&format!("k{i}"), b"some value").unwrap();
        ends.push(s.log_bytes() as usize);
    }
    (fs::read(dir.join(LOG)).unwrap(), ends)
}

#[test]
fn a_crash_at_any_byte_loses_only_the_last_record() {
    let dir = tempfile::tempdir().unwrap();
    let (log, ends) = three_records(dir.path());
    for cut in 0..=log.len() {
        fs::write(dir.path().join(LOG), &log[..cut]).unwrap();
        let complete = ends.iter().filter(|end| **end <= cut).count() - 1;
        let mut s = open(&dir);
        assert_eq!(
            s.keys().count(),
            complete,
            "the crash left {cut} bytes, the records end at {ends:?}"
        );
        s.set("new", b"!").unwrap();
        drop(s);
        let s = open(&dir);
        assert_eq!(
            s.keys().count(),
            complete + 1,
            "after the crash at {cut} a new record was written behind the broken one"
        );
        assert_eq!(s.get("new"), Some(&b"!"[..]));
    }
}

#[test]
fn damage_in_the_middle_is_reported_and_not_cut_off() {
    let dir = tempfile::tempdir().unwrap();
    let (log, ends) = three_records(dir.path());
    for at in 0..ends[2] {
        let mut bad = log.clone();
        bad[at] ^= 0b0100_0000;
        fs::write(dir.path().join(LOG), &bad).unwrap();
        let start = *ends.iter().rfind(|end| **end <= at).unwrap() as u64;
        match Store::open(dir.path()) {
            Err(Error::Corrupt { offset }) => {
                assert_eq!(offset, start, "the damaged record begins here")
            }
            Err(e) => panic!("byte {at}: {e:?}"),
            Ok(s) => panic!(
                "byte {at} is damaged, but the store opens with the keys {:?}",
                s.keys().collect::<Vec<_>>()
            ),
        }
        assert_eq!(
            fs::read(dir.path().join(LOG)).unwrap(),
            bad,
            "the evidence must stay for a repair"
        );
    }
}

#[test]
fn a_last_record_with_a_broken_payload_is_an_unfinished_write() {
    let dir = tempfile::tempdir().unwrap();
    let (mut log, ends) = three_records(dir.path());
    let last = log.len() - 1;
    log[last] ^= 1;
    fs::write(dir.path().join(LOG), &log).unwrap();
    let s = open(&dir);
    assert_eq!(s.keys().collect::<Vec<_>>(), ["k0", "k1"]);
    assert_eq!(s.log_bytes(), ends[2] as u64);
}

#[test]
fn compact_keeps_the_data_and_drops_the_history() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    for i in 0..200 {
        s.set("counter", i.to_string().as_bytes()).unwrap();
        s.set(&format!("k{}", i % 10), &[i as u8; 50]).unwrap();
    }
    s.delete("k3").unwrap();
    let (data, big) = (content(&s), s.log_bytes());
    s.compact().unwrap();
    assert!(
        s.log_bytes() < big / 10,
        "{big} bytes before, {} after",
        s.log_bytes()
    );
    assert_eq!(
        s.log_bytes(),
        fs::metadata(dir.path().join(LOG)).unwrap().len()
    );
    assert_eq!(content(&s), data);
    assert!(!dir.path().join(NEW_LOG).exists());

    s.set("after", b"1").unwrap();
    drop(s);
    let s = open(&dir);
    assert_eq!(
        s.get("after"),
        Some(&b"1"[..]),
        "this was written into the old file, which has no name any more"
    );
    assert_eq!(s.keys().count(), data.len() + 1);
    assert_eq!(s.get("k3"), None, "a deleted key must not come back");
}

#[test]
fn a_crash_during_compaction_does_no_harm() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    s.set("a", b"1").unwrap();
    drop(s);
    fs::write(dir.path().join(NEW_LOG), b"half a log").unwrap();
    let mut s = open(&dir);
    assert_eq!(
        s.get("a"),
        Some(&b"1"[..]),
        "the old log is still the valid one"
    );
    assert!(!dir.path().join(NEW_LOG).exists(), "the rest is removed");
    s.compact().unwrap();
    drop(s);
    assert_eq!(open(&dir).get("a"), Some(&b"1"[..]));
}

#[test]
fn an_empty_store_can_be_compacted() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    s.compact().unwrap();
    assert_eq!(s.log_bytes(), 0);
    s.set("a", b"").unwrap();
    assert_eq!(
        open(&dir).get("a"),
        Some(&b""[..]),
        "an empty value is a value"
    );
}
