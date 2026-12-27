// pipeline: A pipeline that can stop
//
// Import a huge file, resize a million images, check a stream of payments: many
// programs are a pipeline. One thread reads the input, several workers do the
// expensive part, and one place collects the results:
//
//     input --> [ queue ] --> worker --> results
//                         --> worker -->
//                         --> worker -->
//
// A pipeline for production has to get these things right:
//
//   - The queue is limited (bounded). If the workers are slow, the reader waits.
//     Otherwise the whole input piles up in memory. This is called backpressure.
//   - The results come out in the order of the input, although the workers
//     overtake each other.
//   - After an error it reads no further input. The input may be endless!
//   - A panic in a worker reaches the caller, and nothing hangs.
//
// YOUR TASK: write `process`. Use what you like from the standard library and
// from `crossbeam::channel`. You start from an empty function: plan first which
// thread owns which end of which channel, and when each of them closes.
//
// Check it:  cargo run -- check pipeline
// Stuck?     cargo run -- hint pipeline

/// Calls `work` for every item of `input`, on `workers` threads, and returns the
/// results in the order of the input.
///
/// At most `queue` items wait for a free worker.
///
/// If `work` fails, no more input is read, except for a few items that are on
/// their way already. If several items fail, the error of the one that came first
/// in the input is returned.
///
/// # Panics
/// If `workers` or `queue` is 0, or if `work` panics.
pub fn process<I, R, E>(
    input: I,
    workers: usize,
    queue: usize,
    work: impl Fn(I::Item) -> Result<R, E> + Sync,
) -> Result<Vec<R>, E>
where
    I: Iterator + Send,
    I::Item: Send,
    R: Send,
    E: Send,
{
    assert!(workers > 0 && queue > 0, "a pipeline needs a worker and a place in the queue");
    // TODO
    let _ = (input, work);
    todo!("connect a reader, {workers} workers and a collector")
}
