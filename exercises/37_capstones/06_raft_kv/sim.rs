//! A cluster with a bad network, for the tests. There is nothing to do in this
//! file, but it is worth reading: databases are really tested like this.
//!
//! Everything is decided by one random generator with a seed, so a failing test
//! fails in the same way every time. After every step the simulation checks the
//! promises of Raft, and panics as soon as one is broken.

use crate::kv::{KvStore, Output};
use crate::messages::{Command, Disk, Entry, Message, NodeId, Request};
use crate::{Raft, Role};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::collections::BTreeMap;

struct Running {
    raft: Raft,
    kv: KvStore,
    applied: usize,
}

enum Server {
    Up(Box<Running>),
    /// What was on the disk when the server crashed.
    Down(Disk),
}

struct Flying {
    arrives: u64,
    from: NodeId,
    to: NodeId,
    message: Message,
}

/// Sends one request after the other, and repeats each one until it is answered.
struct Client {
    number: u64,
    waiting: Option<Request>,
    next_try: u64,
    answers: Vec<Output>,
}

pub struct Cluster {
    servers: Vec<Server>,
    network: Vec<Flying>,
    /// Servers can only talk to servers with the same number here.
    sides: Vec<u32>,
    clients: BTreeMap<u64, Client>,
    /// All entries that were ever committed.
    history: Vec<Entry>,
    /// Which server was the leader of a term.
    leaders: BTreeMap<u64, NodeId>,
    rng: StdRng,
    pub now: u64,
    /// Out of 100 messages so many get lost, and so many arrive twice.
    pub loss: u32,
    pub doubles: u32,
}

impl Cluster {
    pub fn new(nodes: usize, seed: u64) -> Self {
        let mut cluster = Cluster {
            servers: vec![],
            network: vec![],
            sides: vec![0; nodes],
            clients: BTreeMap::new(),
            history: vec![],
            leaders: BTreeMap::new(),
            rng: StdRng::seed_from_u64(seed),
            now: 0,
            loss: 0,
            doubles: 0,
        };
        for id in 0..nodes {
            cluster.servers.push(Server::Down(Disk::default()));
            cluster.start(id);
        }
        cluster
    }

    pub fn start(&mut self, id: NodeId) {
        if let Server::Down(disk) = &mut self.servers[id] {
            let disk = std::mem::take(disk);
            let raft = Raft::new(id, self.sides.len(), disk, self.rng.random());
            // The data in memory is gone. It comes back out of the log.
            let running = Running {
                raft,
                kv: KvStore::default(),
                applied: 0,
            };
            self.servers[id] = Server::Up(Box::new(running));
        }
    }

    pub fn crash(&mut self, id: NodeId) {
        if let Server::Up(server) = &self.servers[id] {
            self.servers[id] = Server::Down(server.raft.disk().clone());
        }
    }

    /// Breaks the network: the servers in `side` can only talk to each other,
    /// and the rest too.
    pub fn split(&mut self, side: &[NodeId]) {
        for (id, s) in self.sides.iter_mut().enumerate() {
            *s = side.contains(&id).into();
        }
    }

    pub fn heal(&mut self) {
        self.sides.fill(0);
    }

    /// The leader with the highest term. An old one that doesn't know of the
    /// newer one may exist at the same time.
    pub fn leader(&self) -> Option<NodeId> {
        let leads = |(id, server): (NodeId, &Server)| match server {
            Server::Up(s) if s.raft.role() == Role::Leader => Some((s.raft.term(), id)),
            _ => None,
        };
        self.servers
            .iter()
            .enumerate()
            .filter_map(leads)
            .max()
            .map(|(_, id)| id)
    }

    pub fn raft(&self, id: NodeId) -> &Raft {
        match &self.servers[id] {
            Server::Up(server) => &server.raft,
            Server::Down(_) => panic!("server {id} is down"),
        }
    }

    pub fn committed(&self) -> usize {
        self.history.len()
    }

    pub fn run(&mut self, ticks: u64) {
        (0..ticks).for_each(|_| self.step());
    }

    /// Runs until there is a leader that has committed something in its term.
    pub fn elect(&mut self) -> NodeId {
        for _ in 0..1000 {
            self.step();
            if let Some(id) = self.leader()
                && self
                    .history
                    .last()
                    .is_some_and(|entry| entry.term == self.raft(id).term())
            {
                return id;
            }
        }
        panic!("after 1000 ticks there is still no leader that can commit");
    }

    /// Gives the client its next request. It must not be waiting for another.
    pub fn send(&mut self, client: u64, command: Command) {
        let new = Client {
            number: 0,
            waiting: None,
            next_try: 0,
            answers: vec![],
        };
        let c = self.clients.entry(client).or_insert(new);
        assert!(
            c.waiting.is_none(),
            "client {client} still waits for an answer"
        );
        c.number += 1;
        c.waiting = Some(Request {
            client,
            number: c.number,
            command,
        });
        c.next_try = 0;
    }

    pub fn is_waiting(&self, client: u64) -> bool {
        self.clients
            .get(&client)
            .is_some_and(|c| c.waiting.is_some())
    }

    pub fn answers(&self, client: u64) -> &[Output] {
        self.clients.get(&client).map_or(&[], |c| &c.answers)
    }

    /// Sends a request and runs until the answer is here.
    pub fn ask(&mut self, client: u64, command: Command) -> Output {
        self.send(client, command.clone());
        for _ in 0..3000 {
            self.step();
            if !self.is_waiting(client) {
                return self.answers(client).last().cloned().flatten();
            }
        }
        panic!("no answer to {command:?} within 3000 ticks");
    }

    fn step(&mut self) {
        self.now += 1;
        for id in 0..self.servers.len() {
            if let Server::Up(server) = &mut self.servers[id] {
                server.raft.tick();
            }
            self.after(id);
        }
        self.clients_try();
        let now = self.now;
        let mut arrived: Vec<_> = self.network.extract_if(.., |m| m.arrives <= now).collect();
        while !arrived.is_empty() {
            let m = arrived.swap_remove(self.rng.random_range(0..arrived.len()));
            if self.sides[m.from] != self.sides[m.to] {
                continue;
            }
            if let Server::Up(server) = &mut self.servers[m.to] {
                server.raft.step(m.from, m.message);
            }
            self.after(m.to);
        }
    }

    /// Clients don't know who the leader is. They ask anybody, and ask again if
    /// the answer takes too long.
    fn clients_try(&mut self) {
        let mut touched = vec![];
        for client in self.clients.values_mut() {
            let Some(request) = &client.waiting else {
                continue;
            };
            if self.now < client.next_try {
                continue;
            }
            let id = self.rng.random_range(0..self.servers.len());
            if let Server::Up(server) = &mut self.servers[id]
                && server.raft.propose(request.clone()).is_some()
            {
                client.next_try = self.now + 30;
                touched.push(id);
            }
        }
        touched.into_iter().for_each(|id| self.after(id));
    }

    /// Sends the messages of a server, executes what it has committed, and
    /// checks the promises.
    fn after(&mut self, id: NodeId) {
        let Server::Up(server) = &mut self.servers[id] else {
            return;
        };
        for (to, message) in server.raft.take_messages() {
            assert_ne!(to, id, "server {id} sends a message to itself: {message:?}");
            let copies = if self.rng.random_range(0..100) < self.doubles {
                2
            } else {
                1
            };
            for _ in 0..copies {
                if self.rng.random_range(0..100) >= self.loss {
                    let arrives = self.now + self.rng.random_range(1..=3);
                    self.network.push(Flying {
                        arrives,
                        from: id,
                        to,
                        message: message.clone(),
                    });
                }
            }
        }

        if server.raft.role() == Role::Leader {
            let term = server.raft.term();
            let first = *self.leaders.entry(term).or_insert(id);
            assert_eq!(
                first, id,
                "the servers {first} and {id} are both leaders of term {term}"
            );
        }

        for entry in server.raft.take_committed() {
            match self.history.get(server.applied) {
                None => self.history.push(entry.clone()),
                Some(old) => assert_eq!(
                    *old,
                    entry,
                    "a committed entry has changed! Index {}, server {id}, tick {}",
                    server.applied + 1,
                    self.now
                ),
            }
            server.applied += 1;
            let Some(request) = &entry.request else {
                continue;
            };
            let output = server.kv.apply(request);
            if let Some(client) = self.clients.get_mut(&request.client)
                && client
                    .waiting
                    .as_ref()
                    .is_some_and(|w| w.number == request.number)
            {
                client.waiting = None;
                client.answers.push(output);
            }
        }
    }
}
