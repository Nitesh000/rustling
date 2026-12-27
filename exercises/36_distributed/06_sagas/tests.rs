use sagas::*;
use std::collections::HashMap;

const STEPS: [&str; 3] = ["flight", "hotel", "payment"];

/// What a service does with the attempts for one step.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    Works,
    Refuses,
    /// So many answers get lost. The booking happens with the first attempt.
    LosesAnswers(usize),
    /// So many requests get lost before the service sees them.
    LosesRequests(usize),
}

#[derive(Default)]
struct Sim {
    log: Vec<Event>,
    plans: HashMap<&'static str, Plan>,
    attempts: HashMap<String, usize>,
    booked: Vec<String>,
    /// Everything that was asked of the services, in order.
    calls: Vec<String>,
    failing_undos: usize,
    /// The process dies at this operation.
    crash_at: Option<usize>,
    /// Does the operation still happen when the process dies?
    crash_after_effect: bool,
    operations: usize,
}

impl Sim {
    fn new(plans: &[(&'static str, Plan)]) -> Self {
        Sim {
            plans: plans.iter().copied().collect(),
            ..Default::default()
        }
    }

    fn crashes_now(&mut self) -> bool {
        self.operations += 1;
        assert!(
            self.operations < 200,
            "this saga never ends, last calls: {:?}",
            &self.calls[self.calls.len().saturating_sub(5)..]
        );
        self.crash_at == Some(self.operations)
    }

    /// Does `effect`, with a crash before or after it if this is the moment.
    fn operation<T>(&mut self, effect: impl FnOnce(&mut Self) -> T) -> Result<T, Crash> {
        let crash = self.crashes_now();
        if crash && !self.crash_after_effect {
            return Err(Crash);
        }
        let result = effect(self);
        if crash { Err(Crash) } else { Ok(result) }
    }
}

impl World for Sim {
    fn read_log(&self) -> Vec<Event> {
        self.log.clone()
    }

    fn append(&mut self, event: Event) -> Result<(), Crash> {
        self.operation(|sim| sim.log.push(event))
    }

    fn execute(&mut self, saga: u64, step: &str) -> Result<Reply, Crash> {
        assert_eq!(
            saga, 77,
            "the services recognize repetitions by the saga id"
        );
        self.operation(|sim| {
            assert!(
                !sim.log.iter().any(|e| matches!(e, Event::GoBack { .. })),
                "{step} was executed after the decision to go back"
            );
            sim.calls.push(step.to_string());
            let attempt = sim.attempts.entry(step.to_string()).or_default();
            *attempt += 1;
            let reply = match sim.plans.get(step).copied().unwrap_or(Plan::Works) {
                Plan::Refuses => return Reply::Refused,
                Plan::LosesRequests(n) if *attempt <= n => return Reply::Timeout,
                Plan::LosesAnswers(n) if *attempt <= n => Reply::Timeout,
                _ => Reply::Ok,
            };
            if !sim.booked.iter().any(|b| b == step) {
                sim.booked.push(step.to_string());
            }
            reply
        })
    }

    fn undo(&mut self, saga: u64, step: &str) -> Result<bool, Crash> {
        assert_eq!(saga, 77);
        self.operation(|sim| {
            assert!(
                sim.log.iter().any(|e| matches!(e, Event::GoBack { .. })),
                "write the decision to the log before undoing {step}"
            );
            sim.calls.push(format!("undo {step}"));
            if sim.failing_undos > 0 {
                sim.failing_undos -= 1;
                return false;
            }
            sim.booked.retain(|b| b != step);
            true
        })
    }
}

fn done(step: &str) -> Event {
    Event::Done(step.into())
}

#[test]
fn a_trip_without_problems() {
    let mut sim = Sim::new(&[]);
    assert_eq!(run(77, &STEPS, &mut sim), Ok(Outcome::Completed));
    assert_eq!(sim.calls, STEPS);
    assert_eq!(
        sim.log,
        [
            done("flight"),
            done("hotel"),
            done("payment"),
            Event::Completed
        ]
    );
    assert_eq!(run(77, &STEPS, &mut sim), Ok(Outcome::Completed));
    assert_eq!(
        sim.calls.len(),
        3,
        "a saga that has ended does nothing more"
    );
}

#[test]
fn a_refusal_undoes_the_earlier_steps_in_reverse() {
    let mut sim = Sim::new(&[("payment", Plan::Refuses)]);
    sim.failing_undos = 2;
    assert_eq!(run(77, &STEPS, &mut sim), Ok(Outcome::Cancelled));
    assert_eq!(
        sim.calls,
        [
            "flight",
            "hotel",
            "payment",
            "undo hotel",
            "undo hotel",
            "undo hotel",
            "undo flight"
        ],
        "the refused step has nothing to undo, and an undo that fails is tried again"
    );
    assert!(sim.booked.is_empty());
    assert_eq!(
        sim.log[2..],
        [
            Event::GoBack {
                failed: "payment".into(),
                unclear: false
            },
            Event::Undone("hotel".into()),
            Event::Undone("flight".into()),
            Event::Cancelled,
        ]
    );
    assert_eq!(run(77, &STEPS, &mut sim), Ok(Outcome::Cancelled));
    assert_eq!(sim.calls.len(), 7);
}

#[test]
fn a_timeout_is_tried_again() {
    for plan in [Plan::LosesAnswers(2), Plan::LosesRequests(2)] {
        let mut sim = Sim::new(&[("hotel", plan)]);
        assert_eq!(
            run(77, &STEPS, &mut sim),
            Ok(Outcome::Completed),
            "{plan:?}"
        );
        assert_eq!(sim.calls, ["flight", "hotel", "hotel", "hotel", "payment"]);
    }
}

#[test]
fn a_step_without_any_answer_is_undone_as_well() {
    for plan in [Plan::LosesAnswers(99), Plan::LosesRequests(99)] {
        let mut sim = Sim::new(&[("hotel", plan)]);
        assert_eq!(
            run(77, &STEPS, &mut sim),
            Ok(Outcome::Cancelled),
            "{plan:?}"
        );
        assert_eq!(
            sim.calls,
            [
                "flight",
                "hotel",
                "hotel",
                "hotel",
                "undo hotel",
                "undo flight"
            ],
            "nobody knows whether the hotel is booked, so it must be cancelled"
        );
        assert!(sim.booked.is_empty(), "still booked: {:?}", sim.booked);
    }
}

#[test]
fn the_first_step_can_fail_too() {
    let mut sim = Sim::new(&[("flight", Plan::Refuses)]);
    assert_eq!(run(77, &STEPS, &mut sim), Ok(Outcome::Cancelled));
    assert_eq!(sim.calls, ["flight"]);
}

/// The most important test: the process dies at every possible point, before
/// or after the operation took effect, and starts again.
#[test]
fn a_crash_at_any_point_leaves_no_half_trip() {
    use Plan::*;
    let scenarios = [
        Works,
        Refuses,
        LosesAnswers(2),
        LosesAnswers(99),
        LosesRequests(99),
    ];
    for step in STEPS {
        for plan in scenarios {
            for after in [false, true] {
                for crash_at in 1..=15 {
                    let mut sim = Sim::new(&[(step, plan)]);
                    sim.crash_at = Some(crash_at);
                    sim.crash_after_effect = after;
                    let first = run(77, &STEPS, &mut sim);
                    let story = format!(
                        "{step} {plan:?}, crash at operation {crash_at} (after its effect: {after})"
                    );
                    if sim.operations >= crash_at {
                        assert_eq!(first, Err(Crash), "{story}: a crash is passed on at once");
                        assert_eq!(
                            sim.operations, crash_at,
                            "{story}: a dead process did something"
                        );
                    }
                    let outcome = run(77, &STEPS, &mut sim).expect("the second run does not crash");
                    let want: &[&str] = if outcome == Outcome::Completed {
                        &STEPS
                    } else {
                        &[]
                    };
                    assert_eq!(
                        sim.booked, want,
                        "{story}: {outcome:?}, but the bookings are wrong. Calls: {:?}",
                        sim.calls
                    );
                    if matches!(plan, Works | LosesAnswers(2)) {
                        assert_eq!(
                            outcome,
                            Outcome::Completed,
                            "{story}: nothing failed, only we did"
                        );
                    }
                }
            }
        }
    }
}
