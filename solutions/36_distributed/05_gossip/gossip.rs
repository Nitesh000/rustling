// gossip: Who is alive? Ask a neighbour (one possible solution)

pub mod sim;

use rand::{Rng, seq::IteratorRandom};
use std::collections::{BTreeMap, BTreeSet};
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
        self.version.beat += 1;
    }

    /// Everything we know, about ourselves too.
    pub fn digest(&self) -> Digest {
        let others = self
            .others
            .iter()
            .map(|(name, m)| (name.clone(), m.version));
        others.chain([(self.me.clone(), self.version)]).collect()
    }

    /// The digest of another node arrives. `now` is our own clock.
    pub fn merge(&mut self, now: Duration, digest: &Digest) {
        for (name, &version) in digest {
            // Nobody knows more about us than we do.
            if *name == self.me {
                continue;
            }
            match self.others.get_mut(name) {
                // An old number that comes round again is no sign of life.
                Some(member) if version <= member.version => {}
                Some(member) => {
                    *member = Member {
                        version,
                        seen_at: now,
                    }
                }
                None => {
                    self.others.insert(
                        name.clone(),
                        Member {
                            version,
                            seen_at: now,
                        },
                    );
                }
            }
        }
    }

    /// The names of all nodes that are alive, sorted, with ourselves. A node is
    /// alive if its version grew less than `fail_after` ago.
    pub fn alive(&self, now: Duration) -> Vec<String> {
        let fresh = |m: &Member| now.saturating_sub(m.seen_at) < self.fail_after;
        let others = self
            .others
            .iter()
            .filter(|(_, m)| fresh(m))
            .map(|(name, _)| name);
        let mut names: Vec<_> = others.chain([&self.me]).cloned().collect();
        names.sort();
        names
    }

    /// Chooses up to `count` different nodes for the next messages, at random
    /// from all nodes and seeds that we know, but never ourselves.
    pub fn pick_peers(&self, rng: &mut impl Rng, count: usize) -> Vec<String> {
        // Dead nodes are candidates on purpose. After a network failure each
        // side sees the other one as dead, and somebody has to try.
        let all: BTreeSet<&String> = self.others.keys().chain(&self.seeds).collect();
        all.into_iter()
            .filter(|name| **name != self.me)
            .cloned()
            .sample(rng, count)
    }
}
