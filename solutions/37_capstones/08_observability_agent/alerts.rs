//! Raises an alarm when a value is too high for too long.

use crate::aggregate::{Aggregator, Query};
use crate::parse::Series;

#[derive(Debug, Clone)]
pub struct Rule {
    pub name: String,
    pub series: Series,
    pub query: Query,
    /// The value is bad if it is higher than this.
    pub above: f64,
    /// It must be bad for this long before anybody is woken up. A short peak is
    /// normal, and people who get false alarms stop reading them.
    pub for_ms: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Firing { rule: String, value: f64 },
    Resolved { rule: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Ok,
    /// Bad since this moment, but not for long enough.
    Pending {
        since: i64,
    },
    Firing,
}

#[derive(Debug)]
pub struct Alerts {
    rules: Vec<(Rule, State)>,
}

impl Alerts {
    pub fn new(rules: Vec<Rule>) -> Self {
        Alerts {
            rules: rules.into_iter().map(|rule| (rule, State::Ok)).collect(),
        }
    }

    /// Checks each rule and returns what has changed, in the order of the rules.
    ///
    /// - Bad for at least `for_ms` without a break: one `Firing`. While it goes
    ///   on, no more events. With `for_ms` 0 it fires at the first check.
    /// - Not bad any more: one `Resolved`, but only if it was firing.
    /// - A missing value is not bad.
    pub fn check(&mut self, now: i64, metrics: &Aggregator) -> Vec<Event> {
        let mut events = Vec::new();
        for (rule, state) in &mut self.rules {
            let value = metrics.query(now, &rule.series, rule.query);
            let bad = value.filter(|v| *v > rule.above);
            *state = match (*state, bad) {
                (State::Firing, Some(_)) => State::Firing,
                (State::Firing, None) => {
                    events.push(Event::Resolved {
                        rule: rule.name.clone(),
                    });
                    State::Ok
                }
                (_, None) => State::Ok,
                (before, Some(value)) => {
                    let since = if let State::Pending { since } = before {
                        since
                    } else {
                        now
                    };
                    if now - since >= rule.for_ms {
                        events.push(Event::Firing {
                            rule: rule.name.clone(),
                            value,
                        });
                        State::Firing
                    } else {
                        State::Pending { since }
                    }
                }
            };
        }
        events
    }
}
