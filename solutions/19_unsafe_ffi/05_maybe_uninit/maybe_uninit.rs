// maybe_uninit: Memory without a value (one possible solution)

use std::mem::MaybeUninit;

/// A list of at most `N` values that never allocates.
///
/// Invariant: the places `0..len` are filled, all others are empty.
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
        // `get_mut` finds "full" and stays inside of the array in one step.
        match self.places.get_mut(self.len) {
            None => Err(value),
            Some(place) => {
                place.write(value);
                self.len += 1;
                Ok(())
            }
        }
    }

    /// Removes the last value.
    pub fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        // SAFETY: this place was below the old len, so it is filled. The new
        // len doesn't cover it any more, so nobody reads or drops it again.
        Some(unsafe { self.places[self.len].assume_init_read() })
    }

    /// The filled part of the list.
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: the places 0..len are filled.
        unsafe { self.places[..self.len].assume_init_ref() }
    }
}

impl<T, const N: usize> Drop for StackVec<T, N> {
    fn drop(&mut self) {
        let filled = &mut self.places[..self.len];
        // SAFETY: the places 0..len are filled, and after this nobody can use
        // the list any more.
        unsafe { filled.assume_init_drop() };
    }
}

impl<T, const N: usize> Default for StackVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
