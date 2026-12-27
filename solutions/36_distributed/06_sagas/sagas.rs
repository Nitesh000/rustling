// sagas: Undo across services (one possible solution)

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
    let log = world.read_log();
    if log.contains(&Event::Completed) {
        return Ok(Outcome::Completed);
    }
    if log.contains(&Event::Cancelled) {
        return Ok(Outcome::Cancelled);
    }
    let decision = log.iter().find_map(|event| match event {
        Event::GoBack { failed, unclear } => Some((failed.clone(), *unclear)),
        _ => None,
    });
    let mut done: Vec<&str> = steps
        .iter()
        .copied()
        .filter(|s| log.contains(&Event::Done(s.to_string())))
        .collect();

    let (failed, unclear) = match decision {
        Some(decision) => decision,
        None => match go_forward(saga, steps, &mut done, world)? {
            None => {
                world.append(Event::Completed)?;
                return Ok(Outcome::Completed);
            }
            Some((failed, unclear)) => {
                // First the decision, then the first undo. The other way
                // round, a crash in between would send us forward again.
                world.append(Event::GoBack {
                    failed: failed.clone(),
                    unclear,
                })?;
                (failed, unclear)
            }
        },
    };

    if unclear {
        done.push(&failed); // it is the newest one, so it is undone first
    }
    for step in done.into_iter().rev() {
        let undone = Event::Undone(step.to_string());
        if log.contains(&undone) {
            continue;
        }
        // There is no way out of here except success. A real system waits
        // longer and longer between the attempts, and calls a human one day.
        while !world.undo(saga, step)? {}
        world.append(undone)?;
    }
    world.append(Event::Cancelled)?;
    Ok(Outcome::Cancelled)
}

/// Executes the steps that are missing in `done`. Returns the step that failed,
/// and whether it may have happened anyway.
fn go_forward<'a>(
    saga: u64,
    steps: &[&'a str],
    done: &mut Vec<&'a str>,
    world: &mut dyn World,
) -> Result<Option<(String, bool)>, Crash> {
    for &step in &steps[done.len()..] {
        let mut reply = Reply::Timeout;
        for _ in 0..MAX_TRIES {
            reply = world.execute(saga, step)?;
            if reply != Reply::Timeout {
                break;
            }
        }
        match reply {
            Reply::Ok => {
                world.append(Event::Done(step.to_string()))?;
                done.push(step);
            }
            Reply::Refused => return Ok(Some((step.to_string(), false))),
            Reply::Timeout => return Ok(Some((step.to_string(), true))),
        }
    }
    Ok(None)
}
