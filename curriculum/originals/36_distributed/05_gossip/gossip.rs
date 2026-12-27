// gossip: Who is alive? Ask a neighbour
//
// A cluster has hundreds of servers, and all of them must know who is alive.
// If each one asked every other one, the network would do nothing else. With
// gossip each node tells a few random others what it knows, once per second.
// News spreads like a rumour: 2 nodes know it, then 6, then 18, then all.
//
// Every node counts its own heartbeat up. Nodes exchange lists with the highest
// heartbeats they have heard of. If the number of a node doesn't grow for some
// time, the node is probably dead. "Probably" is the best anybody can say: a
// dead node and a broken cable look the same.
//
// Two details that real systems got wrong at first:
//
//   - The clocks differ. So nodes send heartbeats and never times, and each
//     one measures with its own clock how long a number has not changed.
//   - A node that restarts begins again with heartbeat 0. Its generation, a
//     number that grows with every start, makes it newer than its old self.
//
// YOUR TASK: write the methods of `Membership`. The file sim.rs has the
// simulated network, which loses messages and breaks apart on demand. Have a
// look at it, but there is nothing to change.
//
// Check it:  cargo run -- check gossip
// Stuck?     cargo run -- hint gossip

pub mod sim;

use rand::Rng;
use std::collections::BTreeMap;
use std::time::Duration;

/// How new a piece of information about a node is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub generation: u64,
    pub beat: u64,
}

/// What one node tells another: the newest version it knows of each node.
pub type Digest = BTreeMap<String, Version>;

#[derive(Debug)]
struct Member {
    version: Version,
    /// When the version grew the last time, on our own clock.
    seen_at: Duration,
}

/// The view of one node.
#[derive(Debug)]
pub struct Membership {
    me: String,
    version: Version,
    /// Addresses from the configuration, to get into the cluster.
    seeds: Vec<String>,
    /// All other nodes we have heard of, dead or alive.
    others: BTreeMap<String, Member>,
    fail_after: Duration,
}

impl Membership {
    pub fn new(me: &str, generation: u64, seeds: &[&str], fail_after: Duration) -> Self {
        Membership {
            me: me.to_string(),
            version: Version {
                generation,
                beat: 0,
            },
            seeds: seeds.iter().map(|s| s.to_string()).collect(),
            others: BTreeMap::new(),
            fail_after,
        }
    }

    /// Called once per second: this node is still alive.
    pub fn beat(&mut self) {
        todo!("the heartbeat after {:?}", self.version)
    }

    /// Everything we know, about ourselves too.
    pub fn digest(&self) -> Digest {
        todo!("{} and the nodes {:?}", self.me, self.others)
    }

    /// The digest of another node arrives. `now` is our own clock.
    pub fn merge(&mut self, now: Duration, digest: &Digest) {
        todo!("merge {digest:?} at {now:?}")
    }

    /// The names of all nodes that are alive, sorted, with ourselves. A node is
    /// alive if its version grew less than `fail_after` ago.
    pub fn alive(&self, now: Duration) -> Vec<String> {
        todo!(
            "who was seen in the last {:?} before {now:?}?",
            self.fail_after
        )
    }

    /// Chooses up to `count` different nodes for the next messages, at random
    /// from all nodes and seeds that we know, but never ourselves.
    pub fn pick_peers(&self, rng: &mut impl Rng, count: usize) -> Vec<String> {
        todo!(
            "{count} random nodes, {}, not {}, seeds: {:?}",
            rng.next_u32(),
            self.me,
            self.seeds
        )
    }
}
