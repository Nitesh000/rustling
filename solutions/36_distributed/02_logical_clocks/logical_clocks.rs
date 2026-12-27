// logical_clocks: What happened first? (one possible solution)

use std::cmp::Ordering;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
pub struct Lamport {
    time: u64,
}

impl Lamport {
    /// Something happens on this node, for example it sends a message.
    /// Returns the time of the event.
    pub fn tick(&mut self) -> u64 {
        self.time += 1;
        self.time
    }

    /// A message with the time `sent` arrives. Returns the time of this event.
    pub fn receive(&mut self, sent: u64) -> u64 {
        self.time = self.time.max(sent);
        self.tick()
    }
}

/// How many events of each node are known. A node that is missing counts as 0.
#[derive(Debug, Clone, Default)]
pub struct VectorClock {
    counts: BTreeMap<String, u64>,
}

impl VectorClock {
    pub fn get(&self, node: &str) -> u64 {
        self.counts.get(node).copied().unwrap_or(0)
    }

    /// An event happens on `node`.
    pub fn tick(&mut self, node: &str) {
        *self.counts.entry(node.to_string()).or_default() += 1;
    }

    /// Learns everything that `other` knows.
    pub fn merge(&mut self, other: &VectorClock) {
        for (node, &count) in &other.counts {
            let mine = self.counts.entry(node.clone()).or_default();
            *mine = count.max(*mine);
        }
    }

    /// Does `other` know every event that `self` knows?
    fn is_known_by(&self, other: &VectorClock) -> bool {
        // Nodes that only `other` has can't break this: they are 0 here.
        self.counts
            .iter()
            .all(|(node, &count)| count <= other.get(node))
    }
}

impl PartialOrd for VectorClock {
    /// `None` means concurrent.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self.is_known_by(other), other.is_known_by(self)) {
            (true, true) => Some(Ordering::Equal),
            (true, false) => Some(Ordering::Less),
            (false, true) => Some(Ordering::Greater),
            (false, false) => None,
        }
    }
}

impl PartialEq for VectorClock {
    fn eq(&self, other: &Self) -> bool {
        self.partial_cmp(other) == Some(Ordering::Equal)
    }
}

/// All versions of one value that are not outdated.
#[derive(Debug, Clone, Default)]
pub struct Versions<T> {
    list: Vec<(VectorClock, T)>,
}

impl<T: Clone> Versions<T> {
    /// Stores a version that arrives from a client or from another replica.
    /// Versions may arrive in any order, and more than once.
    pub fn put(&mut self, clock: VectorClock, value: T) {
        if self.list.iter().any(|(known, _)| *known >= clock) {
            return;
        }
        self.list.retain(|(known, _)| !(*known < clock));
        self.list.push((clock, value));
    }

    /// Returns all current values, and a clock that covers all of them. A
    /// client that writes its answer to them ticks this clock first.
    pub fn read(&self) -> (VectorClock, Vec<T>) {
        let mut all = VectorClock::default();
        for (clock, _) in &self.list {
            all.merge(clock);
        }
        (
            all,
            self.list.iter().map(|(_, value)| value.clone()).collect(),
        )
    }
}
