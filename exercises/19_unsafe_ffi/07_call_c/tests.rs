use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr;

use call_c::*;

/// Counts what the current thread has allocated and not freed yet.
struct Counting;

thread_local! {
    static LIVE: Cell<i64> = const { Cell::new(0) };
}

// SAFETY: everything is passed on to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = LIVE.try_with(|n| n.set(n.get() + 1));
        // SAFETY: the caller keeps the rules of `alloc`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let _ = LIVE.try_with(|n| n.set(n.get() - 1));
        // SAFETY: the caller keeps the rules of `dealloc`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

fn mean(stats: *const Stats) -> Result<f64, i32> {
    let mut out = -1.0;
    // SAFETY: the tests only pass live handles or null.
    match unsafe { stats_mean(stats, &mut out) } {
        STATS_OK => Ok(out),
        code => {
            assert_eq!(out, -1.0, "stats_mean must not write to `out` when it returns an error");
            Err(code)
        }
    }
}

fn new_handle() -> *mut Stats {
    let stats = stats_new();
    assert!(!stats.is_null(), "stats_new must return a pointer to a new Stats");
    stats
}

#[test]
fn qsort_sorts() {
    let mut v = [5, -3, 9, 0, 5, -100];
    sort_with_c(&mut v);
    assert_eq!(v, [-100, -3, 0, 5, 5, 9]);
    sort_with_c(&mut []);
}

#[test]
fn qsort_copes_with_extreme_numbers() {
    let mut v = [i32::MAX, 0, i32::MIN, -1, 1];
    sort_with_c(&mut v);
    assert_eq!(v, [i32::MIN, -1, 0, 1, i32::MAX], "`a - b` overflows for big numbers. Compare instead");
}

#[test]
fn a_handle_collects_values() {
    let s = new_handle();
    let values = [1.0, 4.0];
    // SAFETY: a live handle, and pointers that match the lengths.
    unsafe {
        assert_eq!(stats_add(s, values.as_ptr(), 2), STATS_OK);
        assert_eq!(mean(s), Ok(2.5));
        assert_eq!(stats_add(s, [10.0].as_ptr(), 1), STATS_OK);
        assert_eq!(mean(s), Ok(5.0), "the handle remembers earlier values");
        stats_free(s);
    }
}

#[test]
fn null_gives_an_error_code_and_not_a_crash() {
    let s = new_handle();
    // SAFETY: the functions allow null.
    unsafe {
        assert_eq!(stats_add(ptr::null_mut(), [1.0].as_ptr(), 1), STATS_NULL);
        assert_eq!(stats_add(s, ptr::null(), 3), STATS_NULL, "`values` can be null too");
        assert_eq!(stats_mean(s, ptr::null_mut()), STATS_NULL, "`out` can be null too");
        assert_eq!(mean(ptr::null()), Err(STATS_NULL));
        stats_free(ptr::null_mut());
        stats_free(s);
    }
}

#[test]
fn no_values_have_no_mean() {
    let s = new_handle();
    assert_eq!(mean(s), Err(STATS_EMPTY));
    // SAFETY: a live handle that isn't used again.
    unsafe { stats_free(s) };
}

#[test]
fn a_panic_becomes_an_error_code() {
    let s = new_handle();
    let values = [2.0, 4.0, f64::NAN, 100.0];
    // SAFETY: a live handle, and a pointer that matches the length.
    unsafe {
        assert_eq!(stats_add(s, values.as_ptr(), 4), STATS_PANIC);
        assert_eq!(mean(s), Ok(3.0), "the values before the bad one are kept");
        assert_eq!(stats_add(s, [6.0].as_ptr(), 1), STATS_OK, "the handle still works");
        assert_eq!(mean(s), Ok(4.0));
        stats_free(s);
    }
}

#[test]
fn free_really_frees() {
    let before = LIVE.get();
    let s = new_handle();
    assert_eq!(LIVE.get(), before + 1, "a handle is one allocation");
    // SAFETY: a live handle that isn't used again.
    unsafe { stats_free(s) };
    assert_eq!(LIVE.get(), before, "stats_free must give the memory back");
}
