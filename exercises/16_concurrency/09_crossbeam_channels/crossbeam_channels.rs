// crossbeam_channels: Waiting for several things
//
// Channels of the crate `crossbeam` can do two things that `std::sync::mpsc`
// can't. You can clone the receiver, so many workers share one queue. And you can
// wait for several channels at once:
//
//     select_biased! {
//         recv(orders) -> msg => match msg {
//             Ok(order) => ...,
//             Err(RecvError) => ...,   // all senders are gone, the queue is empty
//         },
//         recv(alarm) -> _ => ...,
//     }
//
// If more than one channel is ready, `select_biased!` takes the first in the
// list, and `select!` takes any of them.
//
// Be careful with a closed channel: it is ALWAYS ready, with an `Err`. If one of
// two channels is closed, the loop must still serve the other one. Replace the
// closed receiver with `never()`, which is never ready.
//
// YOUR TASK: write the main loop of a print server's worker.
//
// Check it:  cargo run -- check crossbeam_channels
// Stuck?     cargo run -- hint crossbeam_channels

use crossbeam::channel::Receiver;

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
    urgent: Receiver<String>,
    normal: Receiver<String>,
    stop: Receiver<()>,
    mut print: impl FnMut(String),
) -> Ended {
    // TODO
    let _ = (urgent, normal, stop);
    print("...".to_string());
    todo!("a loop with select_biased!")
}
