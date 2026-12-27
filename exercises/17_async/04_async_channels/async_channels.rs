// async_channels: Ask the owner
//
// Instead of sharing data behind a lock, one task can own it. Everybody else
// sends messages to that task. This is called an actor. Tokio has the channels:
//
//   - `mpsc`: many senders, one receiver. Here: the way to the actor. It is
//     bounded, so `send` waits when the actor is too busy.
//   - `oneshot`: exactly one value. Here: the way back. Every question carries
//     the sender for its own answer.
//
//     let (reply, answer) = oneshot::channel();
//     tx.send(Command::Count { item, reply }).await?;
//     let count = answer.await?;
//
// YOUR TASK: write the loop of the actor and the methods of `Stock`.
//
//   - The actor ends when the last `Stock` is dropped.
//   - If somebody asks and doesn't wait for the answer, the actor carries on.
//   - If the actor is gone, the methods return `StockError::Closed`.
//
// Check it:  cargo run -- check async_channels
// Stuck?     cargo run -- hint async_channels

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
    // TODO: handle all commands
    while let Some(Command::Add { item, count }) = commands.recv().await {
        items.insert(item, count);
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
        // TODO
        let (reply, _answer) = oneshot::channel();
        let _ = Command::Take { item: item.to_string(), count, reply };
        todo!("send the command and wait for the answer")
    }
}
