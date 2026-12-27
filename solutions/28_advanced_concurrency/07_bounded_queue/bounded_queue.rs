// bounded_queue: A queue without locks (one possible solution)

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

    /// The slot for position `p`. The capacity is a power of two, so this stays
    /// right even when the counters overflow and start again at 0.
    fn slot(&self, p: usize) -> &Slot<T> {
        &self.slots[p % self.slots.len()]
    }

    /// Adds a value at the end. Gives it back if the queue is full.
    pub fn push(&self, value: T) -> Result<(), T> {
        let mut p = self.tail.load(Ordering::Relaxed);
        loop {
            let slot = self.slot(p);
            // Acquire pairs with the Release in `pop`: the old value has really
            // been taken out before we write a new one.
            let turn = slot.turn.load(Ordering::Acquire);
            // As a signed difference, so that an overflow doesn't matter.
            match turn.wrapping_sub(p) as isize {
                0 => match Self::claim(&self.tail, p) {
                    Ok(()) => {
                        // SAFETY: it is our turn, and claiming `p` succeeded, so
                        // no other thread touches this slot. It is empty.
                        slot.value.with_mut(|v| unsafe { (*v).write(value) });
                        // Release: the value is written before others see the turn.
                        slot.turn.store(p.wrapping_add(1), Ordering::Release);
                        return Ok(());
                    }
                    Err(newer) => p = newer,
                },
                ..0 => return Err(value),
                1.. => p = self.tail.load(Ordering::Relaxed),
            }
        }
    }

    /// Takes the first value, or `None` if the queue is empty.
    pub fn pop(&self) -> Option<T> {
        let mut p = self.head.load(Ordering::Relaxed);
        loop {
            let slot = self.slot(p);
            let turn = slot.turn.load(Ordering::Acquire);
            match turn.wrapping_sub(p.wrapping_add(1)) as isize {
                0 => match Self::claim(&self.head, p) {
                    Ok(()) => {
                        // SAFETY: the push with number `p` has written this value,
                        // and only we have claimed `p`, so it is read once.
                        let value = slot.value.with_mut(|v| unsafe { (*v).assume_init_read() });
                        slot.turn.store(p.wrapping_add(self.capacity()), Ordering::Release);
                        return Some(value);
                    }
                    Err(newer) => p = newer,
                },
                ..0 => return None,
                1.. => p = self.head.load(Ordering::Relaxed),
            }
        }
    }

    /// Tries to take position `p`. Otherwise returns the current position.
    fn claim(counter: &AtomicUsize, p: usize) -> Result<(), usize> {
        // Relaxed: this only hands out numbers. The data is protected by `turn`.
        // The weak version may fail without a reason, which is fine in a loop.
        counter
            .compare_exchange_weak(p, p.wrapping_add(1), Ordering::Relaxed, Ordering::Relaxed)
            .map(|_| ())
    }
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        // `&mut self`: no other thread is left, so popping finds everything.
        while self.pop().is_some() {}
    }
}
