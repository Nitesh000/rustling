use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::BTreeMap;

use b_tree::{BTree, MAX_ENTRIES, Node};

/// Checks the rules of a B-tree. Returns the depth.
fn check<K: Ord + std::fmt::Debug, V>(node: &Node<K, V>, is_root: bool) -> usize {
    let n = node.entries.len();
    assert!(n <= MAX_ENTRIES, "a node has {n} entries, but {MAX_ENTRIES} is the limit");
    assert!(is_root || n >= MAX_ENTRIES / 2, "a node has only {n} entries. Split in the middle");
    assert!(node.entries.is_sorted_by(|a, b| a.0 < b.0), "the entries of a node must be sorted");
    if node.children.is_empty() {
        return 1;
    }
    assert_eq!(node.children.len(), n + 1, "an inner node has one child more than entries");
    let depths: Vec<usize> = node.children.iter().map(|c| check(c, false)).collect();
    assert!(depths.iter().all(|&d| d == depths[0]), "all leaves must have the same depth: {depths:?}");
    depths[0] + 1
}

/// The same numbers in each run, in a wild order.
fn random(count: usize) -> impl Iterator<Item = u64> {
    let mut x = 42_u64;
    std::iter::repeat_with(move || {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        x >> 33
    })
    .take(count)
}

#[test]
fn a_few_entries() {
    let mut t = BTree::default();
    assert_eq!(t.get(&5), None);
    assert_eq!(t.insert(5, "five"), None);
    assert_eq!(t.insert(3, "three"), None);
    assert_eq!(t.insert(5, "FIVE"), Some("five"), "the old value comes back");
    assert_eq!((t.get(&3), t.get(&5), t.get(&4)), (Some(&"three"), Some(&"FIVE"), None));
    check(t.root(), true);
}

#[test]
fn the_first_split() {
    let mut t = BTree::default();
    for k in 1..=MAX_ENTRIES {
        t.insert(k, ());
    }
    assert_eq!(check(t.root(), true), 1, "{MAX_ENTRIES} entries still fit into one node");
    t.insert(MAX_ENTRIES + 1, ());
    assert_eq!(check(t.root(), true), 2, "now there are too many for one node");
    assert_eq!(t.root().entries.len(), 1, "the middle entry becomes the new root");
}

#[test]
fn every_order_gives_a_good_tree() {
    let up: Vec<u64> = (0..5000).collect();
    let down: Vec<u64> = (0..5000).rev().collect();
    let wild: Vec<u64> = random(5000).map(|x| x % 3000).collect();
    for keys in [up, down, wild] {
        let (mut tree, mut model) = (BTree::default(), BTreeMap::new());
        for (i, &k) in keys.iter().enumerate() {
            assert_eq!(tree.insert(k, i), model.insert(k, i), "insert({k}) returns the old value");
        }
        let depth = check(tree.root(), true);
        assert!(depth <= 6, "the tree is {depth} levels deep");
        for k in 0..5001 {
            assert_eq!(tree.get(&k), model.get(&k), "get({k})");
        }
    }
}

#[test]
fn ranges_include_the_start_but_not_the_end() {
    let (mut tree, mut model) = (BTree::default(), BTreeMap::new());
    for k in random(600).map(|x| x % 1000) {
        tree.insert(k, k * 2);
        model.insert(k, k * 2);
    }
    for (from, to) in [(0, 1000), (0, 0), (10, 11), (100, 500), (333, 334), (990, 5000), (2000, 3000)] {
        let expected: Vec<(&u64, &u64)> = model.range(from..to).collect();
        assert_eq!(tree.range(&from, &to), expected, "range({from}, {to})");
    }
    assert_eq!(tree.range(&500, &100), [], "an empty range, not a panic");
}

thread_local!(static COMPARED: Cell<usize> = const { Cell::new(0) });

/// A key that counts how often it is compared.
#[derive(Debug, PartialEq, Eq)]
struct Counted(u64);

impl Ord for Counted {
    fn cmp(&self, other: &Self) -> Ordering {
        COMPARED.set(COMPARED.get() + 1);
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for Counted {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[test]
fn searching_looks_at_few_entries() {
    let mut tree = BTree::default();
    for k in 0..20_000 {
        tree.insert(Counted(k), k);
    }
    COMPARED.set(0);
    assert_eq!(tree.get(&Counted(12_345)), Some(&12_345));
    assert!(COMPARED.get() <= 40, "get compared {} keys of 20000", COMPARED.get());

    COMPARED.set(0);
    assert_eq!(tree.range(&Counted(7_000), &Counted(7_010)).len(), 10);
    assert!(COMPARED.get() <= 200, "a range of 10 entries compared {} keys of 20000", COMPARED.get());
}
