use fast_hashing::{FastMap, Fnv1a, tally};
use std::cell::Cell;
use std::hash::{Hash, Hasher};

fn fnv(parts: &[&[u8]]) -> u64 {
    let mut hasher = Fnv1a::default();
    for part in parts {
        hasher.write(part);
    }
    hasher.finish()
}

// The expected values come from the official FNV test list.
#[test]
fn known_hashes() {
    assert_eq!(fnv(&[b""]), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv(&[b"a"]), 0xaf63_dc4c_8601_ec8c, "FNV-1a does XOR first and multiplies afterwards");
    assert_eq!(fnv(&[b"foobar"]), 0x8594_4171_f739_67e8);
}

#[test]
fn a_key_can_arrive_in_parts() {
    assert_eq!(fnv(&[b"foo", b"bar"]), fnv(&[b"foobar"]), "write must continue where the last call stopped");
}

#[test]
fn the_map_works_with_it() {
    let mut ports: FastMap<&str, u16> = FastMap::default();
    ports.insert("http", 80);
    ports.insert("https", 443);
    assert_eq!(ports.get("https"), Some(&443));
    assert_eq!(ports.get("ssh"), None);
}

#[test]
fn tally_counts() {
    let counts = tally(&["tea", "cup", "tea", "tea"]);
    assert_eq!(counts.len(), 2);
    assert_eq!(counts[&"tea"], 3);
    assert_eq!(counts[&"cup"], 1);
    assert!(tally::<u8>(&[]).is_empty());
}

thread_local!(static HASHED: Cell<usize> = const { Cell::new(0) });

/// A key that counts how often it is hashed.
#[derive(PartialEq, Eq)]
struct Key(u32);

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        HASHED.set(HASHED.get() + 1);
        self.0.hash(state);
    }
}

#[test]
fn every_key_is_hashed_once() {
    let keys: Vec<Key> = (0..5000).map(|n| Key(n % 1000)).collect();
    HASHED.set(0);
    let counts = tally(&keys);
    let hashed = HASHED.get();
    assert_eq!(counts.len(), 1000);
    assert!(counts.values().all(|&n| n == 5));
    assert_eq!(hashed, keys.len(), "5000 keys, but {hashed} hashes. Look for repeated lookups, and for a map that grows and has to move its keys");
}
