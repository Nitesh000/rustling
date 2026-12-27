// logical_clocks: What happened first?
//
// The clocks of two servers never show exactly the same time. If you order
// events by wall clock time, an answer can be older than its question, and the
// "newest" write may be the one from the server whose clock is wrong.
//
// Logical clocks count events instead of seconds.
//
// A Lamport clock is one number. Each event adds one, and each message carries
// the number. The receiver jumps ahead if it is behind. So an effect always
// has a bigger number than its cause. But the other direction doesn't hold: a
// smaller number doesn't prove that something happened before.
//
// A vector clock has one counter per node, and it can tell the difference:
//
//     {a: 2, b: 1}  <  {a: 2, b: 3}      the second one knows all of the first
//     {a: 2, b: 1}  ?  {a: 1, b: 2}      concurrent: nobody knew of the other
//
// YOUR TASK: write both clocks, and a store that uses vector clocks. It never
// loses a write: of two concurrent versions it keeps both, and a client that
// has read both can merge them.
//
// Check it:  cargo run -- check logical_clocks
// Stuck?     cargo run -- hint logical_clocks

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
        todo!("the time after {}", self.time)
    }

    /// A message with the time `sent` arrives. Returns the time of this event.
    pub fn receive(&mut self, sent: u64) -> u64 {
        todo!("receive {sent} at {}", self.time)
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
        todo!("count an event of {node} in {:?}", self.counts)
    }

    /// Learns everything that `other` knows.
    pub fn merge(&mut self, other: &VectorClock) {
        todo!("merge {other:?} into {self:?}")
    }
}

impl PartialOrd for VectorClock {
    /// `None` means concurrent.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        todo!("compare {self:?} with {other:?}")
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
        let _ = value;
        todo!("put {clock:?} next to {} versions", self.list.len())
    }

    /// Returns all current values, and a clock that covers all of them. A
    /// client that writes its answer to them ticks this clock first.
    pub fn read(&self) -> (VectorClock, Vec<T>) {
        todo!("read {} versions", self.list.len())
    }
}
