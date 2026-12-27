// spin_lock: Build a lock
//
// A lock needs one bit: taken or free. Two threads must not both see "free"
// and take it, so looking and taking has to be ONE step:
//
//     let was_taken = flag.swap(true, ordering);   // atomic: read and write
//
// A lock also passes data on. Whatever the last owner wrote has to be visible
// to the next one: unlocking is a Release, locking is an Acquire.
//
// This lock "spins": it tries again and again. That only makes sense where a
// thread can't sleep, for example in an operating system. In normal programs
// use `std::sync::Mutex`, which spins shortly and then sleeps.
//
// YOUR TASK: write `try_lock`, `lock`, and the `Drop` that unlocks.
//
// Check it:  cargo run -- check spin_lock
// Stuck?     cargo run -- hint spin_lock

use crate::sync::{AtomicBool, UnsafeCell, spin_loop};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::Ordering;

pub struct SpinLock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: only the thread that owns the lock can reach the value. The value
// moves between threads that way, so it has to be `Send`.
unsafe impl<T: Send> Sync for SpinLock<T> {}

/// Access to the value. The lock is free again when this goes away.
pub struct Guard<'a, T> {
    lock: &'a SpinLock<T>,
    // The guard behaves like a `&mut T`, also for Send and Sync.
    _value: PhantomData<&'a mut T>,
}

impl<T> SpinLock<T> {
    pub fn new(value: T) -> Self {
        SpinLock { locked: AtomicBool::new(false), value: UnsafeCell::new(value) }
    }

    /// Takes the lock if it is free. Never waits.
    pub fn try_lock(&self) -> Option<Guard<'_, T>> {
        // TODO
        let _ = (&self.locked, Ordering::Relaxed);
        todo!("take the lock if it is free, and return a Guard")
    }

    /// Waits until the lock is free and takes it.
    pub fn lock(&self) -> Guard<'_, T> {
        // TODO: tell the processor in every round that this is a waiting loop.
        spin_loop();
        todo!("wait for the lock")
    }
}

impl<T> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        // TODO
    }
}

impl<T> Deref for Guard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: we own the lock as long as the guard lives.
        self.lock.value.with(|value| unsafe { &*value })
    }
}

impl<T> DerefMut for Guard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: we own the lock, and `&mut self` allows only one user.
        self.lock.value.with_mut(|value| unsafe { &mut *value })
    }
}
