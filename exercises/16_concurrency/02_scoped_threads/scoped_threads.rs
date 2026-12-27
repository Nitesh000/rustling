// scoped_threads: Borrowing across threads
//
// A thread from `thread::spawn` must own its data. `thread::scope` promises that
// all threads started inside have ended when it returns. So they may borrow:
//
//     let names = vec!["Ada", "Linus"];
//     thread::scope(|s| {
//         s.spawn(|| println!("{}", names.len()));
//         s.spawn(|| println!("{}", names[0]));
//     });                       // waits for both
//     println!("{names:?}");    // still ours
//
// Two threads may read the same data. If they change it, each one needs a part
// of its own. `chunks_mut(n)` cuts a slice into such parts.
//
// YOUR TASK: write `update_in_parts`. An image filter could use it like this:
//
//     update_in_parts(&mut pixels, 4, |part| {
//         for p in part { *p = p.saturating_add(20); }
//     });
//
// Check it:  cargo run -- check scoped_threads
// Stuck?     cargo run -- hint scoped_threads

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
    // TODO
    let _ = (data, work);
    todo!("start up to {workers} threads in a scope")
}
