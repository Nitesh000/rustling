mod loom_check;

// These tests run in loom, so a forgotten `notify` is a clear error message and
// not a test that hangs.
mod sync {
    pub use loom::sync::{Arc, Condvar, Mutex};
}

#[path = "own_channel.rs"]
#[allow(dead_code)]
mod with_loom;

use loom::thread;
use std::rc::Rc;
use with_loom::channel;

#[test]
fn messages_keep_their_order() {
    loom_check::check(|| {
        let (sender, receiver) = channel();
        assert_eq!(sender.send(1), Ok(()));
        assert_eq!(sender.clone().send(2), Ok(()));
        assert_eq!(receiver.recv(), Some(1));
        assert_eq!(receiver.recv(), Some(2));
    });
}

#[test]
fn messages_survive_their_sender() {
    loom_check::check(|| {
        let (sender, receiver) = channel();
        let second = sender.clone();
        sender.send("last words").unwrap();
        drop(sender);
        drop(second);
        assert_eq!(receiver.recv(), Some("last words"), "read the queue before giving up");
        assert_eq!(receiver.recv(), None, "all senders are gone");
    });
}

#[test]
fn sending_to_nobody_fails() {
    loom_check::check(|| {
        let (sender, receiver) = channel();
        drop(receiver);
        assert_eq!(sender.send(5), Err(5), "give the message back");
    });
}

#[test]
fn unread_messages_are_dropped_with_the_receiver() {
    loom_check::check(|| {
        let (sender, receiver) = channel();
        let message = Rc::new(());
        sender.send(message.clone()).unwrap();
        drop(receiver);
        assert_eq!(Rc::strong_count(&message), 1, "nobody can read the message any more, so free it");
    });
}

#[test]
fn the_receiver_wakes_up_for_a_message() {
    loom_check::check(|| {
        let (sender, receiver) = channel();
        let other = {
            let sender = sender.clone();
            thread::spawn(move || sender.send(7).unwrap())
        };
        assert_eq!(receiver.recv(), Some(7));
        other.join().unwrap();
        drop(sender);
    });
}

#[test]
fn the_receiver_wakes_up_when_the_last_sender_leaves() {
    loom_check::check(|| {
        let (sender, receiver) = channel::<u32>();
        let other = thread::spawn(move || drop(sender));
        assert_eq!(receiver.recv(), None);
        other.join().unwrap();
    });
}

#[test]
fn two_senders() {
    loom_check::check(|| {
        let (sender, receiver) = channel();
        let threads = [1, 2].map(|n| {
            let sender = sender.clone();
            thread::spawn(move || sender.send(n).unwrap())
        });
        drop(sender);
        let sum: u32 = std::iter::from_fn(|| receiver.recv()).sum();
        assert_eq!(sum, 3);
        for thread in threads {
            thread.join().unwrap();
        }
    });
}
