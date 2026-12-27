// async_channels: Ask the owner (one possible solution)

use std::collections::HashMap;

use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

#[derive(Debug, PartialEq, Eq)]
pub enum StockError {
    /// There are only this many left.
    NotEnough(u32),
    Closed,
}

enum Command {
    /// Adds items. Nobody waits for an answer.
    Add { item: String, count: u32 },
    /// Takes items out, all of them or none, and answers how many are left.
    Take { item: String, count: u32, reply: oneshot::Sender<Result<u32, StockError>> },
}

/// The actor. It is the only one that ever touches the numbers.
async fn run(mut commands: mpsc::Receiver<Command>) {
    let mut items: HashMap<String, u32> = HashMap::new();
    // `recv` returns `None` when all senders are gone and the queue is empty.
    while let Some(command) = commands.recv().await {
        match command {
            Command::Add { item, count } => *items.entry(item).or_default() += count,
            Command::Take { item, count, reply } => {
                let left = items.entry(item).or_default();
                let result = match left.checked_sub(count) {
                    Some(rest) => {
                        *left = rest;
                        Ok(rest)
                    }
                    None => Err(StockError::NotEnough(*left)),
                };
                // This fails if the caller has given up, for example after a
                // timeout. That is no reason for the actor to stop.
                let _ = reply.send(result);
            }
        }
    }
}

/// Our way to talk to the actor. Clones talk to the same one.
#[derive(Clone)]
pub struct Stock {
    commands: mpsc::Sender<Command>,
}

impl Stock {
    /// Starts an actor with an empty stock.
    pub fn start() -> (Self, JoinHandle<()>) {
        let (tx, rx) = mpsc::channel(16);
        (Self { commands: tx }, tokio::spawn(run(rx)))
    }

    pub async fn add(&self, item: &str, count: u32) -> Result<(), StockError> {
        self.commands
            .send(Command::Add { item: item.to_string(), count })
            .await
            .map_err(|_| StockError::Closed)
    }

    /// Takes `count` items and returns how many are left.
    pub async fn take(&self, item: &str, count: u32) -> Result<u32, StockError> {
        let (reply, answer) = oneshot::channel();
        self.commands
            .send(Command::Take { item: item.to_string(), count, reply })
            .await
            .map_err(|_| StockError::Closed)?;
        // The outer error: the actor ended before it could answer. The inner
        // result is the answer itself.
        answer.await.map_err(|_| StockError::Closed)?
    }
}
