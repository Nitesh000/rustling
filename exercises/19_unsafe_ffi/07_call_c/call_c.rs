// call_c: Rust and C in both directions
//
// C is the language that all others can talk to. Two directions:
//
//     unsafe extern "C" { fn abs(x: c_int) -> c_int; }     // we call C
//     #[unsafe(no_mangle)] pub extern "C" fn f() { }       // C calls us
//
// The usual shape of a library for C is a "handle": C gets a pointer to a
// struct that it can't look into, passes it to every function, and gives it
// back at the end so that we can free it. The rules at this border:
//
// - Every pointer can be null. Check it and return an error code.
// - `Box::into_raw` gives ownership away, `Box::from_raw` takes it back.
// - A panic must not cross the border: it ends the whole process. Catch it with
//   `std::panic::catch_unwind` and return an error code.
//
// YOUR TASK: sort with the C library's `qsort`, then write the four `stats_`
// functions. In C the library looks like this:
//
//     Stats *s = stats_new();
//     double v[] = {1.0, 4.0}, mean;
//     if (stats_add(s, v, 2) == 0 && stats_mean(s, &mean) == 0) { ... }
//     stats_free(s);
//
// Check it:  cargo run -- check call_c
// Stuck?     cargo run -- hint call_c

use std::ffi::{c_int, c_void};

#[allow(dead_code)] // you will call it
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
    // TODO: write an `extern "C" fn` that compares two elements.
    todo!("sort {} values", values.len())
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
    // TODO
    std::ptr::null_mut()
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
    // TODO: call `Stats::add` for every value.
    let _ = (stats, values, len);
    STATS_OK
}

/// Writes the mean to `out`. On an error `out` stays as it was.
///
/// # Safety
///
/// `stats` as in `stats_add`. `out` must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stats_mean(stats: *const Stats, out: *mut f64) -> c_int {
    // TODO: call `Stats::mean`.
    let _ = (stats, out);
    STATS_OK
}

/// Frees a handle. Null is allowed and does nothing, like `free` in C.
///
/// # Safety
///
/// `stats` as in `stats_add`. Nobody may use the handle after this.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stats_free(stats: *mut Stats) {
    // TODO
    let _ = stats;
}
