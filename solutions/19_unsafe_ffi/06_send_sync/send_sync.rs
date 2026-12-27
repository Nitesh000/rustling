// send_sync: A promise about threads (one possible solution)

use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;

/// Owns one value on the heap, like `Box`.
pub struct Owned<T> {
    ptr: NonNull<T>,
}

// SAFETY: an Owned<T> is the only owner of its T. Moving it to another thread
// is the same as moving the T, so it needs exactly what the T needs.
unsafe impl<T: Send> Send for Owned<T> {}

// SAFETY: from a &Owned<T> you can only get a &T. So sharing an Owned<T> is
// fine exactly when sharing the T is.
unsafe impl<T: Sync> Sync for Owned<T> {}

impl<T> Owned<T> {
    pub fn new(value: T) -> Self {
        Owned { ptr: NonNull::from(Box::leak(Box::new(value))) }
    }
}

impl<T> Deref for Owned<T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the pointer comes from a Box and is valid until the drop.
        unsafe { self.ptr.as_ref() }
    }
}

impl<T> DerefMut for Owned<T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as above, and `&mut self` makes sure that we are alone.
        unsafe { self.ptr.as_mut() }
    }
}

impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        // SAFETY: the pointer comes from a Box, and this runs only once.
        drop(unsafe { Box::from_raw(self.ptr.as_ptr()) });
    }
}
