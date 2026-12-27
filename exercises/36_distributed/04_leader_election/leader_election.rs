// leader_election: Two leaders at once
//
// Several servers run the same program, but only one may do the nightly
// billing: the leader. A lock service hands out a lease: a lock that ends by
// itself, so that a crashed leader does not block everybody forever.
//
// The danger is a leader that is not dead but slow. The operating system or a
// long pause can stop a program for seconds at any line. When it wakes up, its
// lease may be over, a new leader works, and the old one goes on with its
// next line as if nothing had happened.
//
// So every lease has a number that grows, the fencing token. The leader sends
// it with every write, and the storage uses it to recognize old leaders.
//
// Last night two leaders wrote bills at the same time.
//
// YOUR TASK: find the three mistakes. `LockService`, `Node` and `Storage` have
// one each. All times come from the caller. `Node` measures with its own clock,
// which runs at the same speed as the one of the service.
//
// Check it:  cargo run -- check leader_election
// Stuck?     cargo run -- hint leader_election

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lease {
    pub token: u64,
    /// The lease is valid for this long after the service has granted it.
    pub length: Duration,
}

/// Runs on a machine of its own.
pub struct LockService {
    length: Duration,
    last_token: u64,
    ends_at: Duration,
}

impl LockService {
    pub fn new(length: Duration) -> Self {
        LockService {
            length,
            last_token: 0,
            ends_at: Duration::ZERO,
        }
    }

    /// Hands out a new lease, if no other lease is valid.
    pub fn acquire(&mut self, now: Duration) -> Option<Lease> {
        if now < self.ends_at {
            return None;
        }
        self.last_token += 1;
        self.ends_at = now + self.length;
        Some(Lease {
            token: self.last_token,
            length: self.length,
        })
    }

    /// Makes a valid lease start again from now. Returns false if the lease is
    /// lost.
    pub fn renew(&mut self, now: Duration, token: u64) -> bool {
        if token == 0 || token > self.last_token {
            return false;
        }
        self.ends_at = now + self.length;
        true
    }
}

/// One of the servers that want to be the leader.
#[derive(Default)]
pub struct Node {
    lease: Option<Lease>,
    valid_until: Duration,
}

impl Node {
    /// The answer to a request arrives. The request was sent at `sent_at`, and
    /// the answer is here at `now`. Used for acquiring and for renewing.
    pub fn lease_granted(&mut self, sent_at: Duration, now: Duration, lease: Lease) {
        debug_assert!(sent_at <= now);
        self.lease = Some(lease);
        self.valid_until = now + lease.length;
    }

    /// The token for the next write, if this node may still see itself as the
    /// leader.
    pub fn token(&self, now: Duration) -> Option<u64> {
        self.lease
            .filter(|_| now < self.valid_until)
            .map(|lease| lease.token)
    }
}

#[derive(Debug, PartialEq)]
pub enum WriteError {
    /// A newer leader has already written.
    OldLeader,
}

/// The place where the leader stores its results.
#[derive(Default)]
pub struct Storage {
    highest_token: u64,
    pub rows: Vec<String>,
}

impl Storage {
    pub fn write(&mut self, token: u64, row: &str) -> Result<(), WriteError> {
        self.highest_token = token;
        self.rows.push(row.to_string());
        Ok(())
    }
}
