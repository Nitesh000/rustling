use std::collections::BTreeMap;

use lsm_tree::LsmTree;

/// A tree in which each entry makes a run of its own.
fn runs(entries: &[(&str, Option<&str>)]) -> LsmTree {
    let mut t = LsmTree::new(1);
    for (k, v) in entries {
        match v {
            Some(v) => t.set(k, v),
            None => t.remove(k),
        }
    }
    t
}

fn pairs(p: &[(&str, &str)]) -> Vec<(String, String)> {
    p.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn a_full_memtable_becomes_a_run() {
    let mut t = LsmTree::new(3);
    for k in ["c", "a", "c", "c"] {
        t.set(k, "1");
    }
    assert!(t.runs().is_empty(), "only two different keys so far");
    t.remove("b");
    assert_eq!(t.runs().len(), 1);
    let keys: Vec<&str> = t.runs()[0].iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["a", "b", "c"], "sorted, and with the tombstone of b");
    assert_eq!(t.get("a"), Some("1"));
}

#[test]
fn the_newest_value_counts() {
    let mut t = LsmTree::new(2);
    for (k, v) in [("a", "1"), ("b", "1"), ("a", "2"), ("c", "2"), ("a", "3")] {
        t.set(k, v);
    }
    assert_eq!((t.get("a"), t.get("b"), t.get("c"), t.get("d")), (Some("3"), Some("1"), Some("2"), None));
}

#[test]
fn removed_means_removed() {
    let t = runs(&[("a", Some("1")), ("a", None)]);
    assert_eq!(t.get("a"), None, "a tombstone ends the search. The older run still has the value");
    assert_eq!(t.scan("a", "z"), []);
    let t = runs(&[("a", Some("1")), ("a", None), ("a", Some("2"))]);
    assert_eq!(t.get("a"), Some("2"), "a removed key can come back");
}

#[test]
fn scan_merges_everything() {
    let mut t = LsmTree::new(3);
    for (k, v) in [("a", "1"), ("b", "1"), ("d", "1"), ("b", "2"), ("c", "2"), ("e", "2"), ("d", "3")] {
        t.set(k, v);
    }
    t.remove("c");
    assert_eq!(t.scan("a", "e"), pairs(&[("a", "1"), ("b", "2"), ("d", "3")]), "`to` is not included");
    assert_eq!(t.scan("bb", "zz"), pairs(&[("d", "3"), ("e", "2")]));
    assert_eq!(t.scan("z", "a"), [], "an empty range, not a panic");
}

#[test]
fn compacting_everything_drops_tombstones() {
    let mut t = runs(&[("a", Some("1")), ("b", Some("1")), ("a", None), ("b", Some("2"))]);
    t.compact(10);
    assert_eq!(t.runs(), [vec![("b".to_string(), Some("2".to_string()))]], "only the newest b is left");
    t.remove("b");
    t.compact(2);
    assert!(t.runs().is_empty(), "nothing remains, so there is no run: {:?}", t.runs());
    t.compact(2); // nothing to do
}

#[test]
fn compacting_some_runs_keeps_tombstones() {
    let mut t = runs(&[("a", Some("1")), ("a", Some("2")), ("a", None)]);
    t.compact(2);
    assert_eq!(t.runs().len(), 2);
    assert_eq!(t.get("a"), None, "the oldest run still has a = 1. Without the tombstone, it comes back to life");
    t.compact(2);
    assert_eq!((t.get("a"), t.runs().len()), (None, 0));
}

#[test]
fn compacting_does_not_touch_the_memtable() {
    let mut t = LsmTree::new(2);
    t.set("a", "1");
    t.set("b", "1");
    t.remove("a"); // still in the memtable
    t.compact(1);
    assert_eq!((t.get("a"), t.get("b")), (None, Some("1")));
    assert_eq!(t.runs().len(), 1);
}

#[test]
fn behaves_like_a_map() {
    let (mut tree, mut model) = (LsmTree::new(8), BTreeMap::new());
    let mut x = 7_u64;
    for step in 0..5000 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let key = format!("k{:02}", (x >> 40) % 60);
        match (x >> 33) % 10 {
            0..6 => {
                tree.set(&key, &step.to_string());
                model.insert(key, step.to_string());
            }
            6..9 => {
                tree.remove(&key);
                model.remove(&key);
            }
            _ => tree.compact((x >> 50) as usize % 5),
        }
        if step % 50 == 0 {
            let all: Vec<_> = model.clone().into_iter().collect();
            assert_eq!(tree.scan("", "z"), all, "scan after step {step}");
            for i in 0..60 {
                let key = format!("k{i:02}");
                assert_eq!(tree.get(&key), model.get(&key).map(String::as_str), "{key} after step {step}");
            }
        }
    }
}
