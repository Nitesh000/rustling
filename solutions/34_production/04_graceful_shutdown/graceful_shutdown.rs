// graceful_shutdown: Stop without losing work (one possible solution)

use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout_at};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Default, PartialEq)]
pub struct Report {
    /// Jobs that ran to their end.
    pub finished: usize,
    /// Jobs that panicked.
    pub failed: usize,
    /// Jobs that were still running after the grace period.
    pub aborted: usize,
    /// Jobs that were in the channel, but were never started, in order.
    pub unstarted: Vec<u32>,
}

pub async fn run_worker<F, Fut>(
    mut jobs: mpsc::Receiver<u32>,
    handler: F,
    shutdown: CancellationToken,
    grace: Duration,
) -> Report
where
    F: Fn(u32) -> Fut,
    Fut: Future<Output = ()> + Send + 'static,
{
    let mut report = Report::default();
    let mut running = JoinSet::new();
    let mut open = true;
    while open || !running.is_empty() {
        tokio::select! {
            // In this order: after the signal no further job may start.
            biased;
            () = shutdown.cancelled() => break,
            Some(done) = running.join_next(), if !running.is_empty() => report.count(done),
            job = jobs.recv(), if open => match job {
                Some(job) => {
                    running.spawn(handler(job));
                }
                None => open = false,
            },
        }
    }

    // Close first: otherwise jobs could arrive while we empty the channel.
    jobs.close();
    while let Some(job) = jobs.recv().await {
        report.unstarted.push(job);
    }

    // One deadline for all. A `timeout` per job would start again every time.
    let deadline = Instant::now() + grace;
    while let Ok(Some(done)) = timeout_at(deadline, running.join_next()).await {
        report.count(done);
    }
    report.aborted = running.len();
    running.shutdown().await;
    report
}

impl Report {
    fn count(&mut self, done: Result<(), tokio::task::JoinError>) {
        match done {
            Ok(()) => self.finished += 1,
            Err(_) => self.failed += 1,
        }
    }
}
