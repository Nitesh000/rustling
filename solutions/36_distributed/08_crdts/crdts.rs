// crdts: Project: a cart that merges itself (one possible solution)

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
        let (plus, minus) = self.parts.entry(replica).or_default();
        if change >= 0 {
            *plus += change.unsigned_abs();
        } else {
            *minus += change.unsigned_abs();
        }
    }

    pub fn value(&self) -> i64 {
        self.parts
            .values()
            .map(|&(plus, minus)| plus as i64 - minus as i64)
            .sum()
    }
}

impl Merge for Counter {
    fn merge(&mut self, other: &Self) {
        for (&replica, &(plus, minus)) in &other.parts {
            let mine = self.parts.entry(replica).or_default();
            // Each sum only grows, so the bigger one is the newer one.
            *mine = (mine.0.max(plus), mine.1.max(minus));
        }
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
        self.merge(&Register {
            time,
            replica,
            value,
        });
    }

    pub fn get(&self) -> &T {
        &self.value
    }
}

impl<T: Clone> Merge for Register<T> {
    fn merge(&mut self, other: &Self) {
        if (other.time, other.replica) > (self.time, self.replica) {
            *self = other.clone();
        }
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
        let tag = self.next_tag(replica);
        self.tags.entry(item).or_default().insert(tag);
    }

    /// Removes all tags of the element that this replica can see.
    pub fn remove(&mut self, item: &T) {
        self.removed
            .extend(self.tags.remove(item).unwrap_or_default());
    }

    pub fn contains(&self, item: &T) -> bool {
        self.tags.contains_key(item)
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.tags.keys()
    }

    fn next_tag(&self, replica: Replica) -> Tag {
        // Removed tags count too. A number that is used again would be
        // dead from the start on all replicas that know of its removal.
        let used = self.tags.values().flatten().chain(&self.removed);
        let last = used.filter(|(r, _)| *r == replica).map(|(_, n)| *n).max();
        (replica, last.unwrap_or(0) + 1)
    }
}

impl<T: Ord + Clone> Merge for OrSet<T> {
    fn merge(&mut self, other: &Self) {
        self.removed.extend(&other.removed);
        for (item, tags) in &other.tags {
            self.tags.entry(item.clone()).or_default().extend(tags);
        }
        self.tags.retain(|_, tags| {
            tags.retain(|tag| !self.removed.contains(tag));
            !tags.is_empty()
        });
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
        if !self.items.contains(&item.to_string()) {
            self.items.add(replica, item.to_string());
        }
        self.amounts
            .entry(item.to_string())
            .or_default()
            .add(replica, by);
    }

    /// Takes an item out. If it comes back later, it starts at 0 again.
    pub fn remove(&mut self, replica: Replica, item: &str) {
        self.items.remove(&item.to_string());
        if let Some(amount) = self.amounts.get_mut(item) {
            amount.add(replica, -amount.value());
        }
    }

    pub fn set_note(&mut self, replica: Replica, time: u64, note: &str) {
        self.note.set(replica, time, note.to_string());
    }

    pub fn note(&self) -> &str {
        self.note.get()
    }

    /// Items with their amounts, sorted by name.
    pub fn list(&self) -> Vec<(&str, i64)> {
        self.items
            .iter()
            .map(|item| (item.as_str(), self.amounts[item].value()))
            .collect()
    }
}

impl Merge for Cart {
    fn merge(&mut self, other: &Self) {
        self.items.merge(&other.items);
        self.note.merge(&other.note);
        for (item, counter) in &other.amounts {
            self.amounts.entry(item.clone()).or_default().merge(counter);
        }
    }
}
