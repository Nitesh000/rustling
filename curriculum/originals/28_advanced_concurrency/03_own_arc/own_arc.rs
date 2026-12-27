// own_arc: Who turns off the light?
//
// An `Arc` is a pointer to a value and a counter of its owners. Cloning adds
// 1, dropping takes 1 away, and the last owner frees the memory:
//
//     let a = Shared::new(5);     // owners: 1
//     let b = a.clone();          // owners: 2
//     drop(a);                    // owners: 1
//     drop(b);                    // owners: 0, so free the value
//
// It works as long as one thread does everything. With two threads loom finds
// orders of events in which the value is never freed, or in which somebody
// changes it while another thread is still reading.
//
// Adding an owner may be `Relaxed`: whoever clones is an owner already, so the
// value can't disappear meanwhile. Is the same true for leaving?
//
// YOUR TASK: repair `Shared`.
//
// Check it:  cargo run -- check own_arc
// Stuck?     cargo run -- hint own_arc

use crate::sync::{AtomicUsize, fence};
use std::ops::Deref;
use std::ptr::NonNull;
use std::sync::atomic::Ordering;

struct Inner<T> {
    owners: AtomicUsize,
    value: T,
}

pub struct Shared<T> {
    inner: NonNull<Inner<T>>,
}

// SAFETY: threads share the value (Sync), and the last one drops it (Send).
unsafe impl<T: Send + Sync> Send for Shared<T> {}
unsafe impl<T: Send + Sync> Sync for Shared<T> {}

impl<T> Shared<T> {
    pub fn new(value: T) -> Self {
        let inner = Box::new(Inner { owners: AtomicUsize::new(1), value });
        Shared { inner: NonNull::from(Box::leak(inner)) }
    }

    fn inner(&self) -> &Inner<T> {
        // SAFETY: the memory is only freed when no owner is left.
        unsafe { self.inner.as_ref() }
    }

    /// Lets the only owner change the value. `None` if there are others.
    pub fn get_mut(&mut self) -> Option<&mut T> {
        if self.inner().owners.load(Ordering::Relaxed) != 1 {
            return None;
        }
        // SAFETY: we are the only owner.
        Some(unsafe { &mut self.inner.as_mut().value })
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        self.inner().owners.fetch_add(1, Ordering::Relaxed);
        Shared { inner: self.inner }
    }
}

impl<T> Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.inner().value
    }
}

impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        if self.inner().owners.load(Ordering::Relaxed) > 1 {
            self.inner().owners.fetch_sub(1, Ordering::Relaxed);
            return;
        }
        fence(Ordering::SeqCst);
        // SAFETY: we are the last owner, and the memory came from a Box.
        drop(unsafe { Box::from_raw(self.inner.as_ptr()) });
    }
}
