//! Runs jobs.

use crate::{Job, Queue};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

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
    let Some(job) = queue.claim(clock(), lease_ms)? else {
        return Ok(Outcome::Idle);
    };
    // The handler gets only the job, and nothing of ours can be left half
    // changed by a panic. So AssertUnwindSafe is true here.
    let result = catch_unwind(AssertUnwindSafe(|| handler(&job)))
        .unwrap_or_else(|panic| Err(format!("panic: {}", panic_text(&*panic))));
    let (still_ours, outcome) = match result {
        Ok(()) => (queue.complete(&job)?, Outcome::Completed),
        Err(error) => (queue.fail(&job, clock(), &error)?, Outcome::Failed(error)),
    };
    Ok(if still_ours {
        outcome
    } else {
        Outcome::LostLease
    })
}

/// `panic!("text")` carries a `&str`, and `panic!("{x}")` a `String`.
fn panic_text(panic: &(dyn Any + Send)) -> &str {
    panic
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| panic.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("unknown")
}
