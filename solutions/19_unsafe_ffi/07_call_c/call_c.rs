// call_c: Rust and C in both directions (one possible solution)

use std::ffi::{c_int, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};

unsafe extern "C" {
    /// Sorts `count` elements of `size` bytes each. `compare` gets pointers to
    /// two elements and returns a number below, equal to or above zero.
    fn qsort(
        base: *mut c_void,
        count: usize,
        size: usize,
        compare: extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

/// Sorts the numbers with `qsort`.
pub fn sort_with_c(values: &mut [i32]) {
    // Inside of `sort_with_c`, so that nobody else can call it with nonsense.
    extern "C" fn compare(a: *const c_void, b: *const c_void) -> c_int {
        // SAFETY: only qsort calls this, with pointers to two of our i32.
        let (a, b) = unsafe { (*a.cast::<i32>(), *b.cast::<i32>()) };
        // `a - b` is a classic in C code, and overflows for big numbers.
        a.cmp(&b) as c_int
    }
    // SAFETY: pointer, count and size describe the slice exactly, and
    // `compare` is a consistent order that never panics.
    unsafe {
        qsort(values.as_mut_ptr().cast(), values.len(), size_of::<i32>(), compare);
    }
}

pub const STATS_OK: c_int = 0;
/// A pointer was null.
pub const STATS_NULL: c_int = 1;
/// There are no values yet.
pub const STATS_EMPTY: c_int = 2;
/// Something went wrong inside of the library.
pub const STATS_PANIC: c_int = 3;

/// C only ever sees a pointer to this.
#[derive(Default)]
pub struct Stats {
    count: u32,
    sum: f64,
}

impl Stats {
    /// Normal Rust code that knows nothing about C.
    fn add(&mut self, value: f64) {
        assert!(!value.is_nan(), "not a number");
        self.count += 1;
        self.sum += value;
    }

    fn mean(&self) -> Option<f64> {
        (self.count > 0).then(|| self.sum / f64::from(self.count))
    }
}

/// Makes a new handle. The caller must free it with `stats_free`.
#[unsafe(no_mangle)]
pub extern "C" fn stats_new() -> *mut Stats {
    Box::into_raw(Box::default())
}

/// Adds `len` values. If a value makes the library panic, the result is
/// `STATS_PANIC`, and the values before it are kept.
///
/// # Safety
///
/// `stats` must be null or a handle from `stats_new` that isn't freed yet.
/// `values` must be null or point to `len` numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stats_add(stats: *mut Stats, values: *const f64, len: usize) -> c_int {
    // SAFETY: the caller promises null or a live handle.
    let Some(stats) = (unsafe { stats.as_mut() }) else { return STATS_NULL };
    if values.is_null() {
        return STATS_NULL;
    }
    // SAFETY: not null, and the caller promises `len` numbers.
    let values = unsafe { std::slice::from_raw_parts(values, len) };
    // AssertUnwindSafe is our promise that a half-finished call leaves Stats in
    // a sensible state. It does: `add` checks before it changes anything.
    let result = catch_unwind(AssertUnwindSafe(|| {
        for &value in values {
            stats.add(value);
        }
    }));
    match result {
        Ok(()) => STATS_OK,
        Err(_) => STATS_PANIC,
    }
}

/// Writes the mean to `out`. On an error `out` stays as it was.
///
/// # Safety
///
/// `stats` as in `stats_add`. `out` must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stats_mean(stats: *const Stats, out: *mut f64) -> c_int {
    // SAFETY: the caller promises null or a live handle.
    let Some(stats) = (unsafe { stats.as_ref() }) else { return STATS_NULL };
    if out.is_null() {
        return STATS_NULL;
    }
    let Some(mean) = stats.mean() else { return STATS_EMPTY };
    // SAFETY: not null, and the caller promises that we may write. `write`
    // doesn't read the old value, which C may never have set.
    unsafe { out.write(mean) };
    STATS_OK
}

/// Frees a handle. Null is allowed and does nothing, like `free` in C.
///
/// # Safety
///
/// `stats` as in `stats_add`. Nobody may use the handle after this.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stats_free(stats: *mut Stats) {
    if !stats.is_null() {
        // SAFETY: the pointer comes from `Box::into_raw` in `stats_new`.
        drop(unsafe { Box::from_raw(stats) });
    }
}
