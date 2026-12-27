// consistent_hashing: A cache cluster that can grow (one possible solution)

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// The position of a text on the ring. The same on every machine.
pub fn hash(text: &str) -> u64 {
    let digest = Sha256::digest(text);
    u64::from_be_bytes(digest[..8].try_into().expect("a SHA-256 has 32 bytes"))
}

pub struct Ring {
    /// Points on the ring for each server.
    points: usize,
    /// Position to server name.
    ring: BTreeMap<u64, String>,
}

impl Ring {
    pub fn new(points: usize) -> Self {
        Ring {
            points,
            ring: BTreeMap::new(),
        }
    }

    /// Adds a server. Adding it twice changes nothing.
    pub fn add(&mut self, node: &str) {
        for i in 0..self.points {
            self.ring
                .insert(hash(&format!("{node}#{i}")), node.to_string());
        }
    }

    pub fn remove(&mut self, node: &str) {
        self.ring.retain(|_, n| n != node);
    }

    /// The server of a key. `None` if there are no servers.
    pub fn node_for(&self, key: &str) -> Option<&str> {
        self.walk(key).next()
    }

    /// The first `count` different servers that follow the key, for storing
    /// copies. Fewer if there are not so many. The first is `node_for(key)`.
    pub fn nodes_for(&self, key: &str, count: usize) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for node in self.walk(key) {
            if found.len() == count {
                break;
            }
            // Neighbouring points often belong to the same server, and two
            // copies on one server protect from nothing.
            if !found.contains(&node) {
                found.push(node);
            }
        }
        found
    }

    /// All points once around the ring, starting at the key.
    fn walk(&self, key: &str) -> impl Iterator<Item = &str> {
        let start = hash(key);
        self.ring
            .range(start..)
            .chain(self.ring.range(..start))
            .map(|(_, node)| node.as_str())
    }
}
