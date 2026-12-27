// crdts: Project: a cart that merges itself
//
// Two people share a shopping cart. One is in a tunnel without a network, but
// the app must work anyway. Later both phones exchange their data, and both
// must show the same cart, without a server that decides.
//
// A CRDT (conflict-free replicated data type) is data with a `merge` that
// always leads to the same result, if messages arrive
//
//     in any order          a + b == b + a
//     in any grouping       (a + b) + c == a + (b + c)
//     more than once        a + a == a
//
// `merge` here receives the whole state of another replica.
//
// YOUR TASK: write four of them. Suggested order:
//
// 1. `Counter`. Why is one number not enough? If both add 1 to 5, then the
//    states are 6 and 6. Is the sum 6 or 7? So count per replica.
// 2. `Register`: the last writer wins. The same time needs a tie-break.
// 3. `OrSet`: a set where an add wins against a remove at the same time. With
//    a plain set, nobody can tell "removed" from "not heard of it yet".
// 4. `Cart`, which is made of the other three. It merges its parts, and that
//    is all: a CRDT made of CRDTs is one, too.
//
// Check it:  cargo run -- check crdts
// Stuck?     cargo run -- hint crdts

use std::collections::{BTreeMap, BTreeSet};

/// Every phone has its own number.
pub type Replica = u32;

pub trait Merge {
    fn merge(&mut self, other: &Self);
}

/// A number that goes up and down.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counter {
    /// For each replica the sum of what it added, and of what it took away.
    parts: BTreeMap<Replica, (u64, u64)>,
}

impl Counter {
    pub fn add(&mut self, replica: Replica, change: i64) {
        todo!("replica {replica} adds {change} to {:?}", self.parts)
    }

    pub fn value(&self) -> i64 {
        todo!("the sum of {:?}", self.parts)
    }
}

impl Merge for Counter {
    fn merge(&mut self, other: &Self) {
        todo!("merge {other:?}")
    }
}

/// One value. The write with the highest time wins, and at the same time the
/// one of the higher replica.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Register<T> {
    time: u64,
    replica: Replica,
    value: T,
}

impl<T: Clone> Register<T> {
    /// An older write than the present one is ignored.
    pub fn set(&mut self, replica: Replica, time: u64, value: T) {
        let _ = (&mut self.value, value);
        todo!("replica {replica} writes at {time}")
    }

    pub fn get(&self) -> &T {
        &self.value
    }
}

impl<T: Clone> Merge for Register<T> {
    fn merge(&mut self, other: &Self) {
        todo!("merge the value from {}, {}", other.time, other.replica)
    }
}

/// Names one single `add`: the n-th one of a replica.
pub type Tag = (Replica, u64);

/// A set where elements can be added and removed again and again.
#[derive(Debug, Clone, PartialEq)]
pub struct OrSet<T: Ord> {
    /// The living tags of each element. An element without tags is not here.
    tags: BTreeMap<T, BTreeSet<Tag>>,
    removed: BTreeSet<Tag>,
}

impl<T: Ord> Default for OrSet<T> {
    fn default() -> Self {
        OrSet {
            tags: BTreeMap::new(),
            removed: BTreeSet::new(),
        }
    }
}

impl<T: Ord + Clone> OrSet<T> {
    pub fn add(&mut self, replica: Replica, item: T) {
        let _ = (&mut self.tags, item);
        todo!("add an element with a new tag of {replica}")
    }

    /// Removes all tags of the element that this replica can see.
    pub fn remove(&mut self, item: &T) {
        let _ = item;
        todo!("remove an element, already removed: {:?}", self.removed)
    }

    pub fn contains(&self, item: &T) -> bool {
        self.tags.contains_key(item)
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.tags.keys()
    }
}

impl<T: Ord + Clone> Merge for OrSet<T> {
    fn merge(&mut self, other: &Self) {
        todo!("merge a set of {} elements", other.tags.len())
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cart {
    items: OrSet<String>,
    /// Stays when an item is removed, so that late changes find their counter.
    amounts: BTreeMap<String, Counter>,
    note: Register<String>,
}

impl Cart {
    /// Changes the amount of an item, and puts it into the cart if necessary.
    pub fn change(&mut self, replica: Replica, item: &str, by: i64) {
        todo!(
            "replica {replica} changes {item} by {by}, items: {:?}",
            self.items
        )
    }

    /// Takes an item out. If it comes back later, it starts at 0 again.
    pub fn remove(&mut self, replica: Replica, item: &str) {
        todo!(
            "replica {replica} removes {item}, amounts: {:?}",
            self.amounts
        )
    }

    pub fn set_note(&mut self, replica: Replica, time: u64, note: &str) {
        self.note.set(replica, time, note.to_string());
    }

    pub fn note(&self) -> &str {
        self.note.get()
    }

    /// Items with their amounts, sorted by name.
    pub fn list(&self) -> Vec<(&str, i64)> {
        todo!("list {:?} with {:?}", self.items, self.amounts)
    }
}

impl Merge for Cart {
    fn merge(&mut self, other: &Self) {
        todo!("merge {other:?} into {:?}", self.note)
    }
}
