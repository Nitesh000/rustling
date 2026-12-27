use consistent_hashing::Ring;
use std::collections::{HashMap, HashSet};

const KEYS: usize = 10_000;

fn ring(nodes: &[&str]) -> Ring {
    let mut ring = Ring::new(200);
    nodes.iter().for_each(|n| ring.add(n));
    ring
}

fn homes(ring: &Ring) -> Vec<String> {
    (0..KEYS)
        .map(|k| ring.node_for(&format!("key{k}")).unwrap().to_string())
        .collect()
}

#[test]
fn small_rings() {
    assert_eq!(ring(&[]).node_for("x"), None);
    assert!(ring(&[]).nodes_for("x", 2).is_empty());
    assert!(
        homes(&ring(&["a"])).iter().all(|n| n == "a"),
        "one server gets every key, also those behind its last point"
    );
}

#[test]
fn a_new_server_takes_only_its_own_share() {
    let mut r = ring(&["a", "b", "c", "d"]);
    let before = homes(&r);
    r.add("e");
    let after = homes(&r);
    let moved: Vec<_> = before.iter().zip(&after).filter(|(x, y)| x != y).collect();
    let share = moved.len() * 100 / KEYS;
    assert!(
        (10..=30).contains(&share),
        "{share} % of the keys moved. The fifth server should take about 20 %"
    );
    assert!(
        moved.iter().all(|(_, new)| *new == "e"),
        "keys moved between old servers, which only empties caches"
    );
}

#[test]
fn a_lost_server_moves_only_its_own_keys() {
    let mut r = ring(&["a", "b", "c", "d"]);
    let before = homes(&r);
    r.remove("b");
    for (old, new) in before.iter().zip(homes(&r)) {
        if old == "b" {
            assert_ne!(new, "b", "b is gone");
        } else {
            assert_eq!(*old, new, "a key of a healthy server moved");
        }
    }
    r.add("b");
    assert_eq!(
        before,
        homes(&r),
        "when it comes back, everything is as before"
    );
}

#[test]
fn the_load_is_spread() {
    let mut count = HashMap::new();
    for node in homes(&ring(&["a", "b", "c", "d"])) {
        *count.entry(node).or_insert(0) += 1;
    }
    assert_eq!(count.len(), 4);
    assert!(
        count.values().all(|n| (KEYS / 8..KEYS / 2).contains(n)),
        "each server should have about {}: {count:?}",
        KEYS / 4
    );
}

#[test]
fn all_clients_agree() {
    let mut other = ring(&["d", "b", "a", "c"]);
    other.add("a");
    assert_eq!(
        homes(&ring(&["a", "b", "c", "d"])),
        homes(&other),
        "the order in which servers were added must not matter"
    );
}

#[test]
fn copies_are_on_different_servers() {
    let r = ring(&["a", "b", "c", "d"]);
    for k in 0..500 {
        let key = format!("key{k}");
        let nodes = r.nodes_for(&key, 3);
        assert_eq!(nodes.len(), 3, "three copies of {key}");
        assert_eq!(
            nodes.iter().collect::<HashSet<_>>().len(),
            3,
            "two copies on the same server: {nodes:?}"
        );
        assert_eq!(Some(nodes[0]), r.node_for(&key));
        assert_eq!(r.nodes_for(&key, 9).len(), 4, "there are only 4 servers");
        assert!(r.nodes_for(&key, 0).is_empty());
    }
}

#[test]
fn the_second_copy_takes_over() {
    let r = ring(&["a", "b", "c", "d"]);
    for k in 0..200 {
        let key = format!("key{k}");
        let nodes = r.nodes_for(&key, 2);
        let mut smaller = ring(&["a", "b", "c", "d"]);
        smaller.remove(nodes[0]);
        assert_eq!(
            smaller.node_for(&key),
            Some(nodes[1]),
            "after a failure the key must be found where its copy is"
        );
    }
}
