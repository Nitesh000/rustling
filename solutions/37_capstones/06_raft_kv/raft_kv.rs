// raft_kv: Capstone: a replicated store with Raft (one possible solution)

pub mod kv;
pub mod messages;
pub mod sim;

use messages::{Disk, Entry, Message, NodeId, Request};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::collections::BTreeSet;

/// A leader sends something to everybody at least this often, in ticks.
pub const HEARTBEAT: u32 = 3;
/// A follower waits between MIN and MAX ticks for its leader. The number is
/// chosen again each time, so that rarely two of them start at the same moment.
pub const MIN_TIMEOUT: u32 = 12;
pub const MAX_TIMEOUT: u32 = 24;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    Follower,
    Candidate,
    Leader,
}

pub struct Raft {
    id: NodeId,
    /// The cluster consists of the nodes 0, 1, ... nodes - 1.
    nodes: usize,
    /// Term, vote and log: all that survives a crash.
    disk: Disk,
    role: Role,
    /// Candidate: who has voted for us, ourselves included.
    votes: BTreeSet<NodeId>,
    /// Leader: for each node the index of the next entry to send.
    next_index: Vec<u64>,
    /// Leader: for each node the last index that is surely the same as ours.
    match_index: Vec<u64>,
    /// The highest index that is committed, as far as we know.
    commit: u64,
    /// The highest index that `take_committed` has returned.
    applied: u64,
    /// Ticks until the next election, or as a leader until the next heartbeat.
    timer: u32,
    rng: StdRng,
    outbox: Vec<(NodeId, Message)>,
}

/// Given: small helpers. Indices of the log start at 1, and 0 means "before the
/// first entry".
impl Raft {
    pub fn new(id: NodeId, nodes: usize, disk: Disk, seed: u64) -> Self {
        let mut raft = Raft {
            id,
            nodes,
            disk,
            role: Role::Follower,
            votes: BTreeSet::new(),
            next_index: vec![],
            match_index: vec![],
            commit: 0,
            applied: 0,
            timer: 0,
            rng: StdRng::seed_from_u64(seed),
            outbox: vec![],
        };
        raft.reset_election_timer();
        raft
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn term(&self) -> u64 {
        self.disk.term
    }

    pub fn commit(&self) -> u64 {
        self.commit
    }

    pub fn disk(&self) -> &Disk {
        &self.disk
    }

    /// The messages that wait to be sent.
    pub fn take_messages(&mut self) -> Vec<(NodeId, Message)> {
        std::mem::take(&mut self.outbox)
    }

    /// A message or a request for a vote arrives from another node.
    pub fn step(&mut self, from: NodeId, message: Message) {
        self.see_term(message.term());
        match message {
            Message::RequestVote {
                term,
                last_index,
                last_term,
            } => {
                self.on_request_vote(from, term, last_index, last_term);
            }
            Message::Vote { term, granted } => self.on_vote(from, term, granted),
            Message::Append {
                term,
                prev_index,
                prev_term,
                entries,
                commit,
            } => {
                self.on_append(from, term, (prev_index, prev_term), entries, commit);
            }
            Message::AppendReply {
                term,
                success,
                index,
            } => {
                self.on_append_reply(from, term, success, index);
            }
        }
    }

    fn send(&mut self, to: NodeId, message: Message) {
        self.outbox.push((to, message));
    }

    fn others(&self) -> impl Iterator<Item = NodeId> + use<> {
        let id = self.id;
        (0..self.nodes).filter(move |node| *node != id)
    }

    fn reset_election_timer(&mut self) {
        self.timer = self.rng.random_range(MIN_TIMEOUT..=MAX_TIMEOUT);
    }

    fn majority(&self) -> usize {
        self.nodes / 2 + 1
    }

    fn last_index(&self) -> u64 {
        self.disk.log.len() as u64
    }

    /// The term of the entry at `index`. 0 for the index 0, and `None` if the
    /// log is not that long.
    fn term_at(&self, index: u64) -> Option<u64> {
        match index {
            0 => Some(0),
            _ => self
                .disk
                .log
                .get(index as usize - 1)
                .map(|entry| entry.term),
        }
    }
}

/// Elections.
impl Raft {
    /// Every message carries the term of its sender. If it is higher than ours,
    /// we have missed something: take over the term, forget the vote, and be a
    /// follower.
    fn see_term(&mut self, term: u64) {
        if term > self.disk.term {
            self.disk.term = term;
            self.disk.voted_for = None;
            if self.role == Role::Leader {
                // The timer counted heartbeats until now.
                self.reset_election_timer();
            }
            self.role = Role::Follower;
        }
    }

    /// A tenth of a second has passed. When the timer runs out, a leader sends
    /// `Append` to all others and waits for HEARTBEAT ticks again. Everybody
    /// else starts an election.
    pub fn tick(&mut self) {
        self.timer = self.timer.saturating_sub(1);
        if self.timer > 0 {
            return;
        }
        if self.role == Role::Leader {
            self.send_append_to_all();
        } else {
            self.start_election();
        }
    }

    /// Begins a new term as a candidate, votes for itself, asks all others for
    /// their vote, and sets the timer for the case that nobody wins. In a
    /// cluster of one node this is already the majority.
    fn start_election(&mut self) {
        self.disk.term += 1;
        self.disk.voted_for = Some(self.id);
        self.role = Role::Candidate;
        self.votes = BTreeSet::from([self.id]);
        self.reset_election_timer();
        let last_index = self.last_index();
        let last_term = self.term_at(last_index).unwrap_or(0);
        for node in self.others() {
            self.send(
                node,
                Message::RequestVote {
                    term: self.disk.term,
                    last_index,
                    last_term,
                },
            );
        }
        if self.votes.len() >= self.majority() {
            self.become_leader();
        }
    }

    /// Answers with `Vote`. It is granted if the term is the current one, we
    /// have not voted for somebody else in it, and the candidate's log is at
    /// least as new as ours: a higher last term wins, and with the same last
    /// term the longer log. Granting resets the election timer.
    fn on_request_vote(&mut self, from: NodeId, term: u64, last_index: u64, last_term: u64) {
        let free = self.disk.voted_for.is_none_or(|node| node == from);
        let mine = (
            self.term_at(self.last_index()).unwrap_or(0),
            self.last_index(),
        );
        // This comparison protects committed entries: they are on a majority,
        // and at least one node of any majority says no to a log without them.
        let granted = term == self.disk.term && free && (last_term, last_index) >= mine;
        if granted {
            self.disk.voted_for = Some(from);
            self.reset_election_timer();
        }
        self.send(
            from,
            Message::Vote {
                term: self.disk.term,
                granted,
            },
        );
    }

    /// Counts votes for the current term. The majority makes us the leader.
    fn on_vote(&mut self, from: NodeId, term: u64, granted: bool) {
        if self.role != Role::Candidate || term != self.disk.term || !granted {
            return;
        }
        // A set, because the network may deliver a vote twice.
        self.votes.insert(from);
        if self.votes.len() >= self.majority() {
            self.become_leader();
        }
    }

    /// Sets `next_index` of all nodes to the end of our log and `match_index`
    /// to 0. Then appends an entry of our own term without a request, because
    /// entries of older terms can only be committed together with one of ours.
    /// Sends it to everybody at once: this also stops other candidates.
    fn become_leader(&mut self) {
        self.role = Role::Leader;
        self.next_index = vec![self.last_index() + 1; self.nodes];
        self.match_index = vec![0; self.nodes];
        self.disk.log.push(Entry {
            term: self.disk.term,
            request: None,
        });
        self.send_append_to_all();
        self.advance_commit();
    }
}

/// Replication.
impl Raft {
    /// A client wants something. Only a leader can accept it: append it to the
    /// log and send it to the others. Returns the index of the entry, which is
    /// not committed yet. `None` if we are not the leader.
    pub fn propose(&mut self, request: Request) -> Option<u64> {
        if self.role != Role::Leader {
            return None;
        }
        self.disk.log.push(Entry {
            term: self.disk.term,
            request: Some(request),
        });
        self.send_append_to_all();
        self.advance_commit();
        Some(self.last_index())
    }

    /// Sends `Append` to all others and restarts the heartbeat timer.
    fn send_append_to_all(&mut self) {
        self.timer = HEARTBEAT;
        for node in self.others() {
            self.send_append(node);
        }
    }

    /// Sends `Append` to one node: all entries from its `next_index` on, maybe
    /// none, together with index and term of the entry in front of them.
    fn send_append(&mut self, to: NodeId) {
        let prev_index = self.next_index[to] - 1;
        let message = Message::Append {
            term: self.disk.term,
            prev_index,
            prev_term: self.term_at(prev_index).unwrap_or(0),
            entries: self.disk.log[prev_index as usize..].to_vec(),
            commit: self.commit,
        };
        self.send(to, message);
    }

    /// The leader of `term` sends entries. `prev` is index and term of the entry
    /// in front of them. Answer with `AppendReply`:
    ///
    /// - An old term: `success: false`, and nothing changes. The sender learns
    ///   our term from the answer.
    /// - From here on the sender is our leader. Be a follower (a candidate has
    ///   lost) and reset the timer.
    /// - Our log has no entry `prev`: `success: false`. `index` helps the leader
    ///   to go back quickly: the end of our log, but less than `prev`.
    /// - Otherwise take over the entries, commit what the leader has committed
    ///   (but only up to the last entry that this message has confirmed), and
    ///   answer `success: true` with the index of this last entry.
    ///
    /// Messages can arrive late, twice and in the wrong order.
    fn on_append(
        &mut self,
        from: NodeId,
        term: u64,
        prev: (u64, u64),
        entries: Vec<Entry>,
        commit: u64,
    ) {
        let (prev_index, prev_term) = prev;
        let refuse = |raft: &Raft, index| Message::AppendReply {
            term: raft.disk.term,
            success: false,
            index,
        };
        if term < self.disk.term {
            self.send(from, refuse(self, 0));
            return;
        }
        self.role = Role::Follower;
        self.reset_election_timer();
        if self.term_at(prev_index) != Some(prev_term) {
            let index = self.last_index().min(prev_index - 1);
            self.send(from, refuse(self, index));
            return;
        }

        let confirmed = prev_index + entries.len() as u64;
        for (index, entry) in (prev_index + 1..).zip(entries) {
            // Cut only at a real difference. This message may be old, and what
            // follows its entries may be new and already committed.
            if self.term_at(index) != Some(entry.term) {
                self.disk.log.truncate(index as usize - 1);
                self.disk.log.push(entry);
            }
        }
        // Not `last_index()`: entries behind `confirmed` may come from an old
        // leader and be different from the ones that are committed.
        self.commit = self.commit.max(commit.min(confirmed));
        self.send(
            from,
            Message::AppendReply {
                term: self.disk.term,
                success: true,
                index: confirmed,
            },
        );
    }

    /// Success: the follower has the same log as we up to `index`. Failure: try
    /// again with the entries behind `index`. Send the next `Append` at once if
    /// the follower still lacks something. Old answers must not turn
    /// `match_index` back.
    fn on_append_reply(&mut self, from: NodeId, term: u64, success: bool, index: u64) {
        if self.role != Role::Leader || term != self.disk.term {
            return;
        }
        if success {
            self.match_index[from] = self.match_index[from].max(index);
            self.next_index[from] = self.match_index[from] + 1;
            self.advance_commit();
        } else {
            let back = self.next_index[from].min(index + 1);
            self.next_index[from] = back.max(self.match_index[from] + 1);
        }
        if self.next_index[from] <= self.last_index() {
            self.send_append(from);
        }
    }
}

/// Commit.
impl Raft {
    /// Leader: commits the highest index that is stored on a majority, if its
    /// entry is from our own term. An older entry can be on a majority and
    /// still be replaced by another leader (figure 8 of the paper). It is
    /// committed together with the first entry of our term behind it.
    fn advance_commit(&mut self) {
        let mut stored = self.match_index.clone();
        stored[self.id] = self.last_index();
        stored.sort_unstable();
        // Sorted from low to high, so a majority has this index or a higher one.
        let index = stored[self.nodes - self.majority()];
        if index > self.commit && self.term_at(index) == Some(self.disk.term) {
            self.commit = index;
        }
    }

    /// The entries that were committed since the last call, in order, for the
    /// state machine to execute.
    pub fn take_committed(&mut self) -> Vec<Entry> {
        let new = self.disk.log[self.applied as usize..self.commit as usize].to_vec();
        self.applied = self.commit;
        new
    }
}
