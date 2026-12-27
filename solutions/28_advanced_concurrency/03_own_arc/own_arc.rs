// own_arc: Who turns off the light? (one possible solution)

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
        // Acquire: when we see that the others have left, we also have to see
        // that they have finished reading. It pairs with the Release in `drop`.
        if self.inner().owners.load(Ordering::Acquire) != 1 {
            return None;
        }
        // SAFETY: we are the only owner.
        Some(unsafe { &mut self.inner.as_mut().value })
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        // Relaxed is enough: we are an owner, so nobody frees the value now.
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
        // Leaving and learning who is last has to be one step. With a load first,
        // two owners can both see 2, both only subtract, and nobody frees.
        // Release: "I am finished with the value".
        if self.inner().owners.fetch_sub(1, Ordering::Release) != 1 {
            return;
        }
        // Acquire: wait for the "finished" of all the others. Only the last owner
        // needs this, so a fence here is cheaper than AcqRel for everybody.
        fence(Ordering::Acquire);
        // SAFETY: we are the last owner, and the memory came from a Box.
        drop(unsafe { Box::from_raw(self.inner.as_ptr()) });
    }
}
