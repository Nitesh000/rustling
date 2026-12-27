// spin_lock: Build a lock (one possible solution)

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
        // Acquire: we see everything that the previous owner wrote.
        let was_locked = self.locked.swap(true, Ordering::Acquire);
        // If it was locked already, storing `true` once more changed nothing.
        // `then_some` would be a bug: it creates a Guard in any case, and dropping
        // that one unlocks a lock that somebody else owns.
        (!was_locked).then(|| Guard { lock: self, _value: PhantomData })
    }

    /// Waits until the lock is free and takes it.
    pub fn lock(&self) -> Guard<'_, T> {
        loop {
            if let Some(guard) = self.try_lock() {
                return guard;
            }
            // Waiting with a plain load is cheaper: `swap` would take the cache
            // line away from the owner in every round.
            while self.locked.load(Ordering::Relaxed) {
                spin_loop();
            }
        }
    }
}

impl<T> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        // Release: everything written under the lock is finished. Because this
        // is a `Drop`, it also happens after `?`, `return` and a panic.
        self.lock.locked.store(false, Ordering::Release);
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
