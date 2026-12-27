// pipeline: A pipeline that can stop (one possible solution)

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use crossbeam::channel::{bounded, unbounded};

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
    let (jobs_tx, jobs_rx) = bounded(queue);
    // This one needs no limit: the results are collected in memory anyway.
    let (results_tx, results_rx) = unbounded();
    let failed = AtomicBool::new(false);
    let (failed, work) = (&failed, &work);

    thread::scope(|s| {
        s.spawn(move || {
            // The position travels with the item, so the order can be restored.
            for job in input.enumerate() {
                // `send` waits while the queue is full: that is the backpressure.
                // It fails when all workers are gone, for example after a panic.
                if jobs_tx.send(job).is_err() || failed.load(Ordering::Relaxed) {
                    break;
                }
            }
            // Dropping `jobs_tx` here ends the loops of the workers.
        });

        for _ in 0..workers {
            let (jobs, results) = (jobs_rx.clone(), results_tx.clone());
            s.spawn(move || {
                // No check of `failed` here. Everything that was read is finished,
                // so an earlier item can still report its own error.
                for (position, item) in jobs {
                    let result = work(item);
                    if result.is_err() {
                        failed.store(true, Ordering::Relaxed);
                    }
                    if results.send((position, result)).is_err() {
                        break;
                    }
                }
            });
        }

        // Only the threads may own these ends now. With `jobs_rx` alive, the
        // reader would never notice that the workers are gone. With `results_tx`
        // alive, the collector below would wait forever.
        drop((jobs_rx, results_tx));

        // A map sorted by position. Collecting into a `Result` stops at the first
        // error, and that is the one of the earliest item.
        let results: BTreeMap<usize, Result<R, E>> = results_rx.iter().collect();
        results.into_values().collect()
        // The scope joins all threads and passes on their panics.
    })
}
