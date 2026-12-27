//! Which backend is next? This part knows nothing about sockets.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

/// So many failures in a row take a healthy backend out.
pub const MAX_FAILURES: u32 = 3;
/// So many successes in a row bring it back. More than one, so that a backend
/// that comes and goes does not get traffic all the time.
pub const MIN_SUCCESSES: u32 = 2;

#[derive(Debug)]
struct Backend {
    addr: SocketAddr,
    /// A backend with weight 2 gets twice as many connections as one with 1.
    weight: usize,
    /// Connections at this moment.
    active: usize,
    healthy: bool,
    /// Results in a row that speak against the present state: failures of a
    /// healthy backend, successes of one that is down.
    against: u32,
}

#[derive(Debug)]
struct State {
    backends: Vec<Backend>,
    /// The index where the next search starts, so that backends with the same
    /// load take turns.
    next: usize,
}

#[derive(Debug)]
pub struct Pool {
    state: Mutex<State>,
}

/// A place at a backend. Dropping it gives the place back.
#[derive(Debug)]
pub struct Lease {
    pool: Arc<Pool>,
    index: usize,
    addr: SocketAddr,
}

impl Lease {
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        self.pool.state.lock().unwrap().backends[self.index].active -= 1;
    }
}

impl Pool {
    /// Backends with their weights, which are at least 1. All start healthy.
    pub fn new(backends: &[(SocketAddr, usize)]) -> Arc<Pool> {
        let backend = |&(addr, weight): &(SocketAddr, usize)| Backend {
            addr,
            weight: weight.max(1),
            active: 0,
            healthy: true,
            against: 0,
        };
        let backends = backends.iter().map(backend).collect();
        Arc::new(Pool {
            state: Mutex::new(State { backends, next: 0 }),
        })
    }

    /// Takes a place at the healthy backend with the lowest load, which is
    /// `active / weight`. Backends with the same load take turns: the search
    /// starts behind the one that was picked last. Skips those in `without`.
    pub fn pick(self: &Arc<Self>, without: &[SocketAddr]) -> Option<Lease> {
        let mut state = self.state.lock().unwrap();
        let State { backends, next } = &mut *state;
        let count = backends.len();
        let index = (0..count)
            .map(|i| (*next + i) % count)
            .filter(|&i| backends[i].healthy && !without.contains(&backends[i].addr))
            // `min_by` keeps the first one of equals, which is what we want.
            .min_by(|&a, &b| {
                let (a, b) = (&backends[a], &backends[b]);
                (a.active * b.weight).cmp(&(b.active * a.weight))
            })?;
        *next = (index + 1) % count;
        // Counted under the same lock. Otherwise a hundred clients that arrive
        // together would all see the same free backend.
        backends[index].active += 1;
        Some(Lease {
            pool: self.clone(),
            index,
            addr: backends[index].addr,
        })
    }

    /// The result of an attempt to connect. MAX_FAILURES failures in a row take
    /// a backend out, MIN_SUCCESSES successes in a row bring it back.
    pub fn report(&self, addr: SocketAddr, ok: bool) {
        let mut state = self.state.lock().unwrap();
        for b in state.backends.iter_mut().filter(|b| b.addr == addr) {
            if ok == b.healthy {
                b.against = 0;
                continue;
            }
            b.against += 1;
            let enough = if b.healthy {
                MAX_FAILURES
            } else {
                MIN_SUCCESSES
            };
            if b.against >= enough {
                b.healthy = ok;
                b.against = 0;
            }
        }
    }

    pub fn addrs(&self) -> Vec<SocketAddr> {
        self.state
            .lock()
            .unwrap()
            .backends
            .iter()
            .map(|b| b.addr)
            .collect()
    }

    pub fn is_healthy(&self, addr: SocketAddr) -> bool {
        self.state
            .lock()
            .unwrap()
            .backends
            .iter()
            .any(|b| b.addr == addr && b.healthy)
    }

    /// Connections at this moment, in the order of the backends.
    pub fn active(&self) -> Vec<usize> {
        self.state
            .lock()
            .unwrap()
            .backends
            .iter()
            .map(|b| b.active)
            .collect()
    }
}
