// scoped_threads: Borrowing across threads (one possible solution)

use std::thread;

/// Cuts `data` into at most `workers` parts of nearly the same size and calls
/// `work` once for each part. Every part gets its own thread. Returns when all
/// are done.
///
/// Empty data needs no thread at all.
///
/// # Panics
/// If `workers` is 0.
pub fn update_in_parts<T: Send>(data: &mut [T], workers: usize, work: impl Fn(&mut [T]) + Sync) {
    assert!(workers > 0, "at least one worker is needed");
    if data.is_empty() {
        return; // chunks_mut(0) would panic
    }

    // Rounding up matters: 10 items for 3 workers are 4 + 4 + 2. Rounding down
    // gives 3 + 3 + 3 + 1, which is one part too many.
    let size = data.len().div_ceil(workers);
    let work = &work; // the threads share the closure and each move a reference
    thread::scope(|s| {
        for part in data.chunks_mut(size) {
            s.spawn(move || work(part));
        }
    });
}
