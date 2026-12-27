// send_sync: A promise about threads
//
// Two marker traits decide what may cross to another thread:
//
//     T: Send   a T may MOVE to another thread
//     T: Sync   a &T may be SHARED with other threads
//
// The compiler implements both for you when all fields have them. Raw pointers
// have neither, so a type with a pointer inside loses both. If you know that
// your type is fine, you can promise it yourself:
//
//     unsafe impl Send for MyHandle {}
//
// It is `unsafe` because a wrong promise allows data races in safe code. For a
// generic type the promise is usually only true under a condition. `Rc<i32>`
// must never leave its thread, and putting it into a box doesn't change that.
//
// YOUR TASK: `Owned<T>` is a small copy of `Box<T>`. Allow it in threads, but
// only when that is right for `T`.
//
// Check it:  cargo run -- check send_sync
// Stuck?     cargo run -- hint send_sync

use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;

/// Owns one value on the heap, like `Box`.
pub struct Owned<T> {
    ptr: NonNull<T>,
}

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
