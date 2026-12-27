// consistent_hashing: A cache cluster that can grow
//
// A cache is too big for one server, so its keys are spread over several. The
// obvious rule is `hash(key) % number_of_servers`. It works until you add a
// server: then nearly every key gets a new home, the caches are empty in
// effect, and the database behind them breaks down.
//
// Consistent hashing puts servers and keys on a ring of numbers, from 0 to
// u64::MAX and then back to 0. A key belongs to the first server that follows
// it on the ring:
//
//     0 ---- A ------- key ---- B ----------- C ---- MAX
//                       belongs to B
//
// A new server takes over a piece of the ring from its neighbour. All other
// keys stay where they are. With one point per server the pieces would differ
// a lot in size, so each server gets many points ("virtual nodes").
//
// YOUR TASK: turn `Ring` into a real ring. You may change its fields. Looking
// up a key must not go through all points.
//
// Check it:  cargo run -- check consistent_hashing
// Stuck?     cargo run -- hint consistent_hashing

use sha2::{Digest, Sha256};

/// The position of a text on the ring. The same on every machine.
pub fn hash(text: &str) -> u64 {
    let digest = Sha256::digest(text);
    u64::from_be_bytes(digest[..8].try_into().expect("a SHA-256 has 32 bytes"))
}

pub struct Ring {
    /// Points on the ring for each server.
    points: usize,
    nodes: Vec<String>,
}

impl Ring {
    pub fn new(points: usize) -> Self {
        Ring {
            points,
            nodes: Vec::new(),
        }
    }

    /// Adds a server. Adding it twice changes nothing.
    pub fn add(&mut self, node: &str) {
        let _ = self.points;
        if !self.nodes.iter().any(|n| n == node) {
            self.nodes.push(node.to_string());
        }
    }

    pub fn remove(&mut self, node: &str) {
        self.nodes.retain(|n| n != node);
    }

    /// The server of a key. `None` if there are no servers.
    pub fn node_for(&self, key: &str) -> Option<&str> {
        let n = self.nodes.len() as u64;
        (n > 0).then(|| self.nodes[(hash(key) % n) as usize].as_str())
    }

    /// The first `count` different servers that follow the key, for storing
    /// copies. Fewer if there are not so many. The first is `node_for(key)`.
    pub fn nodes_for(&self, key: &str, count: usize) -> Vec<&str> {
        self.node_for(key).into_iter().take(count).collect()
    }
}
