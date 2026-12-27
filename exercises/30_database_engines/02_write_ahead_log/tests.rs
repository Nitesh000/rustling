use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;
use write_ahead_log::Wal;

/// "one", an empty record, and "three": 11 + 8 + 13 bytes.
const RECORDS: [&[u8]; 3] = [b"one", b"", b"three"];

fn place() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wal");
    (dir, path)
}

/// The bytes of a log with RECORDS.
fn log() -> Vec<u8> {
    let (_dir, path) = place();
    let mut wal = Wal::open(&path).unwrap().0;
    for r in RECORDS {
        wal.append(r).unwrap();
    }
    drop(wal);
    fs::read(path).unwrap()
}

/// Opens a log with these bytes, adds a record, and opens it once more.
/// Returns what the first opening found.
fn recover(bytes: &[u8], what: &str) -> Vec<Vec<u8>> {
    let (_dir, path) = place();
    fs::write(&path, bytes).unwrap();
    let (mut wal, found) = Wal::open(&path).unwrap_or_else(|e| panic!("{what}: the database doesn't start: {e}"));
    wal.append(b"after the crash").unwrap();
    drop(wal);
    let again = Wal::open(&path).unwrap_or_else(|e| panic!("{what}: it doesn't start a second time: {e}")).1;
    let expected = [&found[..], &[b"after the crash".to_vec()]].concat();
    assert_eq!(again, expected, "{what}: a record that was added after the crash is lost, or old rubbish came back");
    found
}

#[test]
fn records_come_back() {
    assert_eq!(recover(&log(), "a good log"), RECORDS);
    assert_eq!(recover(b"", "an empty log"), Vec::<Vec<u8>>::new());
}

#[test]
fn the_format_is_the_documented_one() {
    let mut h = crc32fast::Hasher::new();
    h.update(b"\x03\0\0\0one");
    let expected = [&b"\x03\0\0\0"[..], &h.finalize().to_le_bytes(), b"one"].concat();
    let log = log();
    assert_eq!(log.len(), 11 + 8 + 13);
    assert_eq!(&log[..11], expected, "length, checksum of length and data, data");
}

#[test]
fn a_cut_can_be_anywhere() {
    let log = log();
    for cut in 0..log.len() {
        let whole = [11, 19, 32].iter().filter(|&&end| end <= cut).count();
        let found = recover(&log[..cut], &format!("cut after {cut} bytes"));
        assert_eq!(found, RECORDS[..whole], "after {cut} of {} bytes, {whole} records are complete", log.len());
    }
}

#[test]
fn every_flipped_bit_is_noticed() {
    let log = log();
    for i in 0..log.len() * 8 {
        let mut broken = log.clone();
        broken[i / 8] ^= 1 << (i % 8);
        let good = [11, 19, 32].iter().filter(|&&end| end <= i / 8).count();
        let found = recover(&broken, &format!("bit {} of byte {} is wrong", i % 8, i / 8));
        assert_eq!(found, RECORDS[..good], "stop at the broken record (byte {})", i / 8);
    }
}

#[test]
fn zeros_are_not_records() {
    let log = [log(), vec![0; 100]].concat();
    assert_eq!(recover(&log, "zeros at the end"), RECORDS, "zeros look like a record of length 0");
}

#[test]
fn a_huge_length_is_harmless() {
    let log = [&log()[..], &[255; 12]].concat();
    assert_eq!(recover(&log, "a length of 4 GB"), RECORDS);
}

#[test]
fn rubbish_is_removed_from_the_file() {
    let (_dir, path) = place();
    fs::write(&path, [&log()[..], b"rubbish"].concat()).unwrap();
    Wal::open(&path).unwrap();
    assert_eq!(fs::metadata(&path).unwrap().len(), 32, "cut the file after the last valid record");
}
