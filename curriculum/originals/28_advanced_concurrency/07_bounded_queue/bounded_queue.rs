// bounded_queue: A queue without locks
//
// Log collectors, thread pools and games pass millions of messages per second
// through a fixed ring of slots. This is the well-known design of Dmitry
// Vyukov, which `crossbeam` uses too. No thread ever waits for a lock.
//
// `tail` counts all pushes and `head` all pops. Position p uses the slot
// p % capacity. The `turn` number of a slot says whose turn it is:
//
//     turn == p               free: the push with number p may write
//     turn == p + 1           full: the pop with number p may read
//     turn == p + capacity    free again, for the push one round later
//
//   push:  1. load tail as p, and the turn of its slot
//          2. turn == p: try to change tail from p to p + 1. If another thread
//             was faster, start again.
//             turn is behind p: the slot still holds an old value, queue full.
//             turn is ahead of p: p is old, start again.
//          3. The slot is ours. Write the value, THEN set turn to p + 1.
//   pop:   the same with head. It waits for p + 1, takes the value out, and
//          sets turn to p + capacity.
//
// The turn passes the value to another thread. Which orderings does that need?
//
// YOUR TASK: write `push`, `pop`, and `Drop` for values nobody took. The tests
// run threads for real, and also check your code with loom.
//
// Check it:  cargo run -- check bounded_queue
// Stuck?     cargo run -- hint bounded_queue

use crate::sync::{AtomicUsize, UnsafeCell};
use std::mem::MaybeUninit;
use std::sync::atomic::Ordering;

struct Slot<T> {
    turn: AtomicUsize,
    value: UnsafeCell<MaybeUninit<T>>,
}

pub struct Queue<T> {
    slots: Box<[Slot<T>]>,
    head: AtomicUsize,
    tail: AtomicUsize,
}

// SAFETY: `turn` gives every slot to one thread at a time. Values move from one
// thread to another, so they have to be `Send`.
unsafe impl<T: Send> Send for Queue<T> {}
unsafe impl<T: Send> Sync for Queue<T> {}

impl<T> Queue<T> {
    /// The capacity is rounded up to a power of two, and to at least 2.
    /// (With 1 slot, "full" and "free again" would be the same number.)
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(2).next_power_of_two();
        let slots = (0..capacity)
            .map(|i| Slot { turn: AtomicUsize::new(i), value: UnsafeCell::new(MaybeUninit::uninit()) })
            .collect();
        Queue { slots, head: AtomicUsize::new(0), tail: AtomicUsize::new(0) }
    }

    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// Adds a value at the end. Gives it back if the queue is full.
    pub fn push(&self, value: T) -> Result<(), T> {
        // TODO: write with `slot.value.with_mut(|v| unsafe { (*v).write(value) });`
        let _ = (value, &self.tail, &self.slots[0].turn, Ordering::Relaxed);
        todo!("push into one of {} slots", self.capacity())
    }

    /// Takes the first value, or `None` if the queue is empty.
    pub fn pop(&self) -> Option<T> {
        // TODO: read with `slot.value.with_mut(|v| unsafe { (*v).assume_init_read() })`
        let _ = (&self.head, &self.slots[0].value);
        todo!("pop from one of {} slots", self.capacity())
    }
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        // TODO: `MaybeUninit` never drops its value by itself.
    }
}
