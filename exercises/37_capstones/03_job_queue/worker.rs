//! Runs jobs.

use crate::{Job, Queue};

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// There was nothing to do.
    Idle,
    Completed,
    /// The handler returned an error or panicked. With the message.
    Failed(String),
    /// It took too long, and another worker has got the job.
    LostLease,
}

/// Claims one job, runs the handler and reports the result to the queue.
/// `clock` gives the present time. Ask it again after the handler, which may
/// have taken long.
///
/// A handler that panics must not end the worker. It counts as failed with the
/// message "panic: " and the text of the panic.
pub fn work_one(
    queue: &mut Queue,
    clock: impl Fn() -> i64,
    lease_ms: i64,
    handler: impl FnOnce(&Job) -> Result<(), String>,
) -> rusqlite::Result<Outcome> {
    let _ = handler;
    todo!(
        "claim at {} for {lease_ms}: {:?}",
        clock(),
        queue.dead_jobs()?
    )
}
