// leader_election: Two leaders at once (one possible solution)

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
        // Only the current lease, and only in time. If nobody has taken over
        // yet, a late leader could go on. But then it would never notice that
        // it had been gone, and the rule "ended means ended" is simpler.
        let valid = token == self.last_token && now < self.ends_at;
        if valid {
            self.ends_at = now + self.length;
        }
        valid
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
        // The service granted it at some moment between the two. The answer may
        // have been on its way for long, so only the early end is safe.
        self.valid_until = sent_at + lease.length;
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
        // The same token again is fine: a leader writes many times.
        if token < self.highest_token {
            return Err(WriteError::OldLeader);
        }
        self.highest_token = token;
        self.rows.push(row.to_string());
        Ok(())
    }
}
