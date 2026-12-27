//! Plays a slow database. You don't change this file.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    NotFound,
    Down,
}

#[derive(Default)]
pub struct Backend {
    names: Mutex<HashMap<u64, String>>,
    loads: AtomicUsize,
    down: AtomicBool,
}

impl Backend {
    pub fn with(names: &[(u64, &str)]) -> Backend {
        let names = names.iter().map(|(id, n)| (*id, n.to_string())).collect();
        Backend { names: Mutex::new(names), ..Default::default() }
    }

    pub async fn load(&self, id: u64) -> Result<String, Failure> {
        self.loads.fetch_add(1, SeqCst);
        wait().await;
        if self.down.load(SeqCst) {
            return Err(Failure::Down);
        }
        self.names.lock().unwrap().get(&id).cloned().ok_or(Failure::NotFound)
    }

    pub async fn store(&self, id: u64, name: &str) -> Result<(), Failure> {
        for _ in 0..10 {
            wait().await;
        }
        self.names.lock().unwrap().insert(id, name.to_string());
        Ok(())
    }

    /// How many times `load` was called.
    pub fn loads(&self) -> usize {
        self.loads.load(SeqCst)
    }

    /// Pulls the plug, or puts it back.
    pub fn set_down(&self, down: bool) {
        self.down.store(down, SeqCst);
    }
}

/// Lets all the other tasks run for a while.
async fn wait() {
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
}
