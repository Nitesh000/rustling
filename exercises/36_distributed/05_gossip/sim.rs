//! A cluster inside one process. One step is one second. All randomness comes
//! from the seed, so a failing test fails in the same way every time.

use crate::{Digest, Membership};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::collections::BTreeMap;
use std::time::Duration;

struct Server {
    /// `None` while the server is down.
    membership: Option<Membership>,
    /// The clocks of the servers show very different times.
    clock_offset: Duration,
    starts: u64,
}

pub struct Cluster {
    servers: BTreeMap<String, Server>,
    rng: StdRng,
    now: Duration,
    /// Out of 100 messages so many get lost.
    pub loss: u32,
    /// Servers on this side can't talk to the rest.
    pub cut_off: Vec<String>,
    pub messages: usize,
}

pub const FAIL_AFTER: Duration = Duration::from_secs(12);

impl Cluster {
    /// Servers n0, n1, ... Each one knows only n0 at the beginning.
    pub fn new(size: usize, seed: u64) -> Self {
        let mut cluster = Cluster {
            servers: BTreeMap::new(),
            rng: StdRng::seed_from_u64(seed),
            now: Duration::from_secs(1000),
            loss: 0,
            cut_off: vec![],
            messages: 0,
        };
        for i in 0..size {
            let clock_offset = Duration::from_secs(i as u64 * 3600);
            let server = Server {
                membership: None,
                clock_offset,
                starts: 0,
            };
            cluster.servers.insert(format!("n{i}"), server);
            cluster.start(&format!("n{i}"));
        }
        cluster
    }

    pub fn start(&mut self, name: &str) {
        let server = self.servers.get_mut(name).expect("a server of the cluster");
        server.starts += 1;
        server.membership = Some(Membership::new(name, server.starts, &["n0"], FAIL_AFTER));
    }

    pub fn crash(&mut self, name: &str) {
        self.servers
            .get_mut(name)
            .expect("a server of the cluster")
            .membership = None;
    }

    pub fn run(&mut self, seconds: usize) {
        for _ in 0..seconds {
            self.step();
        }
    }

    fn step(&mut self) {
        self.now += Duration::from_secs(1);
        let mut sent: Vec<(String, String, Digest)> = vec![];
        for (name, server) in &mut self.servers {
            if let Some(m) = &mut server.membership {
                m.beat();
                for peer in m.pick_peers(&mut self.rng, 2) {
                    sent.push((name.clone(), peer, m.digest()));
                }
            }
        }
        for (from, to, digest) in sent {
            self.messages += 1;
            let cut = self.cut_off.contains(&from) != self.cut_off.contains(&to);
            if cut || self.rng.random_range(0..100) < self.loss {
                continue;
            }
            let server = self
                .servers
                .get_mut(&to)
                .expect("messages go to servers of the cluster");
            if let Some(m) = &mut server.membership {
                m.merge(self.now + server.clock_offset, &digest);
            }
        }
    }

    /// Who is alive in the opinion of each running server?
    pub fn views(&self) -> BTreeMap<String, Vec<String>> {
        let view = |s: &Server| Some(s.membership.as_ref()?.alive(self.now + s.clock_offset));
        self.servers
            .iter()
            .filter_map(|(name, s)| Some((name.clone(), view(s)?)))
            .collect()
    }
}
