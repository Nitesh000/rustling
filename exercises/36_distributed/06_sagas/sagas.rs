// sagas: Undo across services
//
// Booking a trip needs three services: flight, hotel, payment. Each has its own
// database, so there is no transaction around all of them. If the payment is
// refused, somebody has to cancel the flight and the hotel.
//
// A saga is a list of steps, and each step has a compensation that undoes it.
// If a step fails, the ones before it are undone in reverse order:
//
//     flight ok, hotel ok, payment refused, cancel hotel, cancel flight
//
// It must also work if our own process crashes in the middle. So the saga
// writes every result into a log that survives, before it goes on. After a
// restart it reads the log and continues.
//
// The nasty case is the timeout. No answer does not mean that nothing
// happened: maybe the hotel is booked and only the answer was lost.
//
// YOUR TASK: write `run`. The rules:
//
// 1. Execute the steps in order. Append `Done` after each success. When all
//    are done, append `Completed`.
// 2. After a timeout, try the same step again, at most MAX_TRIES times in a
//    row. The services know the saga id, so a repetition does no harm.
// 3. If a step is refused, or gets no answer MAX_TRIES times, append `GoBack`.
//    Then undo in reverse order all steps that have happened or may have
//    happened. Undoing a step that never happened is allowed for unclear steps
//    only. Try each `undo` until it works, and append `Undone` for each.
//    At the end append `Cancelled`.
// 4. `Crash` means that our process dies here. Pass it on with `?`, at once.
//    The next call of `run` gets the same log and must finish the job. A saga
//    that has ended does nothing more.
//
// Check it:  cargo run -- check sagas
// Stuck?     cargo run -- hint sagas

pub const MAX_TRIES: usize = 3;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Done(String),
    /// From here on we only undo. `unclear` means that this step got no answer,
    /// so it may have happened.
    GoBack {
        failed: String,
        unclear: bool,
    },
    Undone(String),
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reply {
    Ok,
    /// The service said no, and nothing has changed there.
    Refused,
    /// No answer. It may have happened or not.
    Timeout,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    Completed,
    Cancelled,
}

/// Our process ends at this point.
#[derive(Debug, PartialEq)]
pub struct Crash;

/// The log and the services. In a real system: a database table and some HTTP
/// clients.
pub trait World {
    fn read_log(&self) -> Vec<Event>;
    fn append(&mut self, event: Event) -> Result<(), Crash>;
    fn execute(&mut self, saga: u64, step: &str) -> Result<Reply, Crash>;
    /// Returns false if it did not work and must be tried again.
    fn undo(&mut self, saga: u64, step: &str) -> Result<bool, Crash>;
}

/// Runs the saga from the start, or from where a crashed run has stopped.
pub fn run(saga: u64, steps: &[&str], world: &mut dyn World) -> Result<Outcome, Crash> {
    todo!(
        "run saga {saga} with {steps:?} from the log {:?}",
        world.read_log()
    )
}
