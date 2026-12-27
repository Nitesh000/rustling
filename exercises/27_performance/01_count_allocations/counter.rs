// Counts how often this thread asks for memory. You don't need to edit this.
//
// `#[global_allocator]` replaces the allocator of the whole program. This one
// counts and then passes the work on to the normal allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

#[global_allocator]
static ALLOCATOR: Counting = Counting;

thread_local! {
    // `const` and `Cell`: the counters themselves never allocate. Every thread
    // has its own, so tests that run at the same time don't disturb each other.
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

fn note(bytes: usize) {
    ALLOCATIONS.set(ALLOCATIONS.get() + 1);
    BYTES.set(BYTES.get() + bytes);
}

// SAFETY: every call goes unchanged to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    // A buffer that grows asks for memory again, so it counts too.
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

/// What a piece of code asked the allocator for.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Work {
    pub allocations: usize,
    pub bytes: usize,
}

/// Runs `f` and counts the memory requests of this thread meanwhile.
pub fn count<R>(f: impl FnOnce() -> R) -> (R, Work) {
    let before = (ALLOCATIONS.get(), BYTES.get());
    let result = f();
    let work = Work { allocations: ALLOCATIONS.get() - before.0, bytes: BYTES.get() - before.1 };
    (result, work)
}
