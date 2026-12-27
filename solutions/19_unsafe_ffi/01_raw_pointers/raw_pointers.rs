// raw_pointers: Pointers without a safety net (one possible solution)

use std::ptr;

/// Adds up `len` numbers that start at `ptr`.
///
/// # Safety
///
/// If `len` is 0, `ptr` can be anything, even null. Otherwise `ptr` must point
/// to `len` initialized numbers in a row that nobody changes during the call.
pub unsafe fn sum_raw(ptr: *const i32, len: usize) -> i64 {
    // A slice from (null, 0) would be undefined behaviour: `from_raw_parts`
    // demands a non-null pointer even for an empty slice.
    if len == 0 {
        return 0;
    }
    // SAFETY: the caller promises `len` initialized numbers behind `ptr`.
    let nums = unsafe { std::slice::from_raw_parts(ptr, len) };
    // Turn a raw pointer into a slice early, and the rest is normal safe code.
    nums.iter().map(|&n| i64::from(n)).sum()
}

/// Swaps the values behind two pointers. `a` and `b` may be the same pointer.
///
/// # Safety
///
/// Both pointers must be valid for reads and writes and properly aligned.
pub unsafe fn swap_raw<T>(a: *mut T, b: *mut T) {
    // `*a` can't move a String out, because then two places would own it.
    // `ptr::read` copies the bytes anyway, and we make up for it: both copies
    // are written back with `ptr::write`, which doesn't drop the old value.
    // SAFETY: the caller promises valid, aligned pointers. No code between the
    // reads and the writes can panic, so nothing is dropped twice.
    unsafe {
        let old_a = ptr::read(a);
        let old_b = ptr::read(b);
        ptr::write(a, old_b);
        ptr::write(b, old_a);
    }
    // In real code this function is `std::ptr::swap(a, b)`.
}

/// Finds the position of `item` in `items` by ADDRESS. An equal value that
/// lives somewhere else doesn't count.
pub fn position_of<T>(items: &[T], item: &T) -> Option<usize> {
    // Comparing pointers never reads through them, so it is safe.
    items.iter().position(|x| ptr::eq(x, item))
}
