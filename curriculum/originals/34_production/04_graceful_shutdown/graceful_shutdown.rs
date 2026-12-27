// graceful_shutdown: Stop without losing work
//
// With every new version your server gets a signal to stop, and some seconds
// later the platform kills it. A worker that ends at once loses the jobs it was
// working on. One that waits forever is killed in the middle. The good way:
//
//   1. Take no new jobs.
//   2. Give the running ones a limited time to finish (the grace period).
//   3. Abort what is still running then.
//   4. Report what was not done, so that another worker can do it.
//
// YOUR TASK: write `run_worker`. It starts every job from the channel as a
// task of its own. It ends when the channel is closed and all jobs are done, or
// after a shutdown as described above. Useful pieces:
//
//     tokio::select! { ... }        waits for whatever comes first
//     JoinSet                       a set of tasks: spawn, join_next, shutdown
//     shutdown.cancelled().await    waits for the signal
//     jobs.close()                  nobody can send any more
//
// Check it:  cargo run -- check graceful_shutdown
// Stuck?     cargo run -- hint graceful_shutdown

use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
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
    let mut running = JoinSet::new();
    if let Ok(job) = jobs.try_recv() {
        running.spawn(handler(job)); // this is how a job starts
    }
    todo!("react to {shutdown:?}, wait for at most {grace:?}, fill in the report")
}
