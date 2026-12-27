// raw_pointers: Pointers without a safety net
//
// A reference is always valid. A raw pointer (`*const T`, `*mut T`) promises
// nothing: it can be null, dangling, or point at the wrong type. That is why
// making one is safe, but reading through one needs `unsafe`:
//
//     let x = 5;
//     let p: *const i32 = &x;     // safe
//     let y = unsafe { *p };      // you promise that p is valid
//
// `p.add(1)` moves on by one ELEMENT, not by one byte.
//
// An `unsafe fn` has rules that the compiler can't check. They stand under
// `# Safety`, and the CALLER must keep them. In edition 2024 the body still
// needs its own `unsafe` blocks. Teams write a `// SAFETY:` comment above each
// one that says why it is fine.
//
// YOUR TASK: write the three functions. One of them needs no `unsafe` at all.
//
// Check it:  cargo run -- check raw_pointers
// Stuck?     cargo run -- hint raw_pointers

/// Adds up `len` numbers that start at `ptr`.
///
/// # Safety
///
/// If `len` is 0, `ptr` can be anything, even null. Otherwise `ptr` must point
/// to `len` initialized numbers in a row that nobody changes during the call.
pub unsafe fn sum_raw(ptr: *const i32, len: usize) -> i64 {
    // TODO
    todo!("add {len} numbers from {ptr:p}")
}

/// Swaps the values behind two pointers. `a` and `b` may be the same pointer.
///
/// # Safety
///
/// Both pointers must be valid for reads and writes and properly aligned.
pub unsafe fn swap_raw<T>(a: *mut T, b: *mut T) {
    // TODO: `let tmp = *a;` doesn't compile for a String. Why not?
    todo!("swap {a:p} and {b:p}")
}

/// Finds the position of `item` in `items` by ADDRESS. An equal value that
/// lives somewhere else doesn't count.
pub fn position_of<T>(items: &[T], item: &T) -> Option<usize> {
    // TODO
    todo!("look for {item:p} in a slice of {}", items.len())
}
