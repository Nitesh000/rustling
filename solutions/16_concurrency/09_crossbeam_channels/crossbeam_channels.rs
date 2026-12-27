// crossbeam_channels: Waiting for several things (one possible solution)

use crossbeam::channel::{Receiver, never, select_biased};

#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    /// Both queues were closed, and all their jobs are printed.
    AllDone,
    /// Somebody asked the worker to stop.
    Stopped,
}

/// Prints jobs until there is nothing left to do.
///
/// - A message on `stop` comes before everything else. The worker returns at once
///   and leaves the waiting jobs alone. If the sender of `stop` is dropped, that
///   means the same.
/// - Urgent jobs come before normal jobs.
/// - The worker waits without using the processor when there is no job.
pub fn print_worker(
    mut urgent: Receiver<String>,
    mut normal: Receiver<String>,
    stop: Receiver<()>,
    mut print: impl FnMut(String),
) -> Ended {
    let mut open_queues = 2;
    while open_queues > 0 {
        select_biased! {
            // `recv` gives Ok(()) or Err(RecvError). Both mean "stop".
            recv(stop) -> _ => return Ended::Stopped,
            recv(urgent) -> job => match job {
                Ok(job) => print(job),
                // Without `never` this arm would win every round from now on, and
                // the normal jobs would wait forever.
                Err(_) => {
                    urgent = never();
                    open_queues -= 1;
                }
            },
            recv(normal) -> job => match job {
                Ok(job) => print(job),
                Err(_) => {
                    normal = never();
                    open_queues -= 1;
                }
            },
        }
    }
    Ended::AllDone
}
