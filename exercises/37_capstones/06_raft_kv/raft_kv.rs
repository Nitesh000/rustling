// raft_kv: Capstone: a replicated store with Raft
//
// Five servers keep the same data. Two of them may die, or the network may
// break in two, and the store goes on without losing or mixing up a single
// write. This is what etcd, Consul and CockroachDB do, with the algorithm that
// you will write here: Raft.
//
// The idea: all servers have the same log of commands. Who executes the same
// commands in the same order has the same data. A leader decides the order.
//
//   Election      Time is divided into terms. A follower that hears nothing for
//                 some time starts a new term and asks for votes. Each server
//                 has one vote per term, so there is at most one leader.
//   Replication   The leader sends its entries to all. Each message says which
//                 entry comes before the new ones. If the follower has a
//                 different one there, it refuses, and the leader goes back.
//   Commit        An entry that is stored on a majority is committed. It can
//                 never get lost, and only now it is executed. Servers vote
//                 only for candidates whose log is at least as new as their
//                 own, so each new leader has all committed entries.
//
// The files:
//
//     raft_kv.rs    one server: the algorithm. No network, no clock, no disk
//     kv.rs         executes the committed commands
//     messages.rs   the types. Read them first. Nothing to do there
//     sim.rs        a cluster with a bad network, for the tests. Nothing to do
//
// A server never does anything by itself. Somebody calls `tick` ten times per
// second, `step` for each message and `propose` for each command, collects the
// outgoing messages with `take_messages`, and stores `disk` before it sends
// them. So every test is a plain function, and every failure can be repeated.
//
// YOUR TASK: fill in every `todo!()`. Suggested order:
//
// 1. kv.rs: it is short and independent.
// 2. Election: `see_term`, `tick`, `start_election`, `on_request_vote`,
//    `on_vote`, `become_leader`. For the time being `send_append` can send
//    messages without entries.
// 3. Replication: `propose`, `send_append`, `on_append`, `on_append_reply`.
// 4. Commit: `advance_commit`, `take_committed`.
//
// Figure 2 of the paper (https://raft.github.io/raft.pdf) has all rules on one page.
//
// Check it:  cargo run -- check raft_kv
// Stuck?     cargo run -- hint raft_kv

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
        todo!("term {term} against {}", self.disk.term)
    }

    /// A tenth of a second has passed. When the timer runs out, a leader sends
    /// `Append` to all others and waits for HEARTBEAT ticks again. Everybody
    /// else starts an election.
    pub fn tick(&mut self) {
        todo!("tick as {:?} with {} left", self.role, self.timer)
    }

    /// Begins a new term as a candidate, votes for itself, asks all others for
    /// their vote, and sets the timer for the case that nobody wins. In a
    /// cluster of one node this is already the majority.
    fn start_election(&mut self) {
        todo!(
            "start the term {}, have {:?}",
            self.disk.term + 1,
            self.votes
        )
    }

    /// Answers with `Vote`. It is granted if the term is the current one, we
    /// have not voted for somebody else in it, and the candidate's log is at
    /// least as new as ours: a higher last term wins, and with the same last
    /// term the longer log. Granting resets the election timer.
    fn on_request_vote(&mut self, from: NodeId, term: u64, last_index: u64, last_term: u64) {
        todo!("{from} wants a vote for {term}, its log ends with {last_index}, {last_term}")
    }

    /// Counts votes for the current term. The majority makes us the leader.
    fn on_vote(&mut self, from: NodeId, term: u64, granted: bool) {
        todo!("{from} votes {granted} in {term}, need {}", self.majority())
    }

    /// Sets `next_index` of all nodes to the end of our log and `match_index`
    /// to 0. Then appends an entry of our own term without a request, because
    /// entries of older terms can only be committed together with one of ours.
    /// Sends it to everybody at once: this also stops other candidates.
    fn become_leader(&mut self) {
        todo!(
            "lead {} nodes, {:?} {:?}",
            self.nodes,
            self.next_index,
            self.match_index
        )
    }
}

/// Replication.
impl Raft {
    /// A client wants something. Only a leader can accept it: append it to the
    /// log and send it to the others. Returns the index of the entry, which is
    /// not committed yet. `None` if we are not the leader.
    pub fn propose(&mut self, request: Request) -> Option<u64> {
        todo!("{:?} gets {request:?}", self.role)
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
        todo!("send entries from {} on", self.next_index[to])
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
        todo!("{from} leads {term} and sends {entries:?} behind {prev:?}, commit {commit}")
    }

    /// Success: the follower has the same log as we up to `index`. Failure: try
    /// again with the entries behind `index`. Send the next `Append` at once if
    /// the follower still lacks something. Old answers must not turn
    /// `match_index` back.
    fn on_append_reply(&mut self, from: NodeId, term: u64, success: bool, index: u64) {
        todo!("{from} says {success}, {index} in {term}")
    }
}

/// Commit.
impl Raft {
    /// Leader: commits the highest index that is stored on a majority, if its
    /// entry is from our own term. An older entry can be on a majority and
    /// still be replaced by another leader (figure 8 of the paper). It is
    /// committed together with the first entry of our term behind it.
    fn advance_commit(&mut self) {
        todo!(
            "commit is {}, the others have {:?}",
            self.commit,
            self.match_index
        )
    }

    /// The entries that were committed since the last call, in order, for the
    /// state machine to execute.
    pub fn take_committed(&mut self) -> Vec<Entry> {
        todo!("entries from {} to {}", self.applied, self.commit)
    }
}
