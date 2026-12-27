// own_channel: Sleep until there is work (one possible solution)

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
        let mut state = self.0.state.lock().unwrap();
        if !state.has_receiver {
            return Err(message);
        }
        state.queue.push_back(message);
        // Unlock first, so that the receiver doesn't wake up only to wait again.
        drop(state);
        self.0.changed.notify_one();
        Ok(())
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
        let mut state = self.0.state.lock().unwrap();
        state.senders -= 1;
        let last = state.senders == 0;
        drop(state);
        // The receiver may be asleep. It has to learn that nothing will come.
        if last {
            self.0.changed.notify_one();
        }
    }
}

impl<T> Receiver<T> {
    /// Waits for the next message. `None` when the queue is empty and all
    /// senders are gone, because then no message can come any more.
    pub fn recv(&self) -> Option<T> {
        let mut state = self.0.state.lock().unwrap();
        loop {
            // The queue first: messages sent before the last sender left count.
            if let Some(message) = state.queue.pop_front() {
                return Some(message);
            }
            if state.senders == 0 {
                return None;
            }
            state = self.0.changed.wait(state).unwrap();
        }
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap();
        state.has_receiver = false;
        let unread = std::mem::take(&mut state.queue);
        drop(state);
        // Dropped without the lock: a message may contain a Sender of this very
        // channel, and its `drop` wants the lock too.
        drop(unread);
    }
}
