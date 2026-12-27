// own_channel: Sleep until there is work
//
// A channel is a queue behind a `Mutex`, and a `Condvar` on which the receiver
// sleeps while the queue is empty:
//
//     let mut state = mutex.lock().unwrap();
//     while nothing_to_do(&state) {
//         state = condvar.wait(state).unwrap();   // unlocks, sleeps, locks
//     }
//
// Why `while`, not `if`? A thread may wake up without a reason. And whoever
// changes what a sleeper is waiting for has to call `notify_one`, or the
// sleeper never wakes up. New messages are not the only such change.
//
// YOUR TASK: write the missing parts. The tests use loom, which reports a
// "deadlock" if a thread can sleep forever.
//
// Check it:  cargo run -- check own_channel
// Stuck?     cargo run -- hint own_channel

use crate::sync::{Arc, Condvar, Mutex};
use std::collections::VecDeque;

struct State<T> {
    queue: VecDeque<T>,
    senders: usize,
    has_receiver: bool,
}

struct Channel<T> {
    state: Mutex<State<T>>,
    changed: Condvar,
}

pub struct Sender<T>(Arc<Channel<T>>);
pub struct Receiver<T>(Arc<Channel<T>>);

pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let channel = Arc::new(Channel {
        state: Mutex::new(State { queue: VecDeque::new(), senders: 1, has_receiver: true }),
        changed: Condvar::new(),
    });
    (Sender(channel.clone()), Receiver(channel))
}

impl<T> Sender<T> {
    /// Puts a message into the queue. If the receiver is gone, nobody will ever
    /// read it: then the message comes back as an error.
    pub fn send(&self, message: T) -> Result<(), T> {
        // TODO
        let _ = (message, &self.0.changed);
        todo!("queue the message and wake the receiver")
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.0.state.lock().unwrap().senders += 1;
        Sender(self.0.clone())
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        // TODO: one sender less.
    }
}

impl<T> Receiver<T> {
    /// Waits for the next message. `None` when the queue is empty and all
    /// senders are gone, because then no message can come any more.
    pub fn recv(&self) -> Option<T> {
        // TODO
        todo!("return a message, or sleep, or give up")
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        // TODO: later `send` calls have to fail. Messages that nobody will read
        // should be dropped now, not when the last sender goes.
    }
}
