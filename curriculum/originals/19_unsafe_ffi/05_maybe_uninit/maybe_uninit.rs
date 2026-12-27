// maybe_uninit: Memory without a value
//
// `Vec` asks the allocator for memory. In a hot loop or on a small device you
// may want a list with a fixed capacity that lives directly on the stack. But
// what is in the places that aren't used yet? A `String` made of random bytes
// is undefined behaviour, even if nobody reads it. `MaybeUninit<T>` is a place
// for a `T` that may be empty:
//
//     let mut place = MaybeUninit::<String>::uninit();
//     place.write(String::from("hi"));                // now it has a value
//     let s = unsafe { place.assume_init_read() };    // moves the value out
//
// The compiler doesn't track which places are filled. You do.
//
// YOUR TASK: finish `StackVec`. The rule that everything relies on:
// the places `0..len` are filled, all others are empty. One thing that a `Vec`
// does for you is missing completely. The tests will tell.
//
// Check it:  cargo run -- check maybe_uninit
// Stuck?     cargo run -- hint maybe_uninit

use std::mem::MaybeUninit;

/// A list of at most `N` values that never allocates.
pub struct StackVec<T, const N: usize> {
    places: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> StackVec<T, N> {
    pub const fn new() -> Self {
        StackVec { places: [const { MaybeUninit::uninit() }; N], len: 0 }
    }

    /// Adds a value at the end. A full list gives the value back.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        // TODO
        let _ = (&mut self.places, value);
        todo!("push onto {} of {N} values", self.len)
    }

    /// Removes the last value.
    pub fn pop(&mut self) -> Option<T> {
        // TODO
        todo!("pop from {} values", self.len)
    }

    /// The filled part of the list.
    pub fn as_slice(&self) -> &[T] {
        // TODO: `self.places[..self.len].assume_init_ref()` turns filled places
        // into values. It is unsafe. Why is it fine here?
        todo!("a slice of {} values", self.len)
    }
}

impl<T, const N: usize> Default for StackVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
