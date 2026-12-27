// observability_agent: Capstone: a monitoring agent
//
// Next to the programs on a server runs a small agent. The programs throw their
// numbers at it, over UDP and without waiting for an answer:
//
//     orders:1|c|#shop:berlin        a counter: one more order
//     queue_length:42|g              a gauge: the value right now
//     checkout:87|ms                 a timer: this one took 87 ms
//
// The agent adds them up, shows the result in the format of Prometheus, and
// raises an alarm when a value is too high for too long. This is the idea
// behind StatsD, Telegraf and the Datadog agent.
//
// The files:
//
//     parse.rs                 one line of text to a sample
//     aggregate.rs             counters, gauges, timers, and the export
//     alerts.rs                rules: ok, pending, firing
//     observability_agent.rs   puts the parts together, and the UDP socket
//
// YOUR TASK: fill in every `todo!()`. Suggested order:
//
// 1. parse.rs. The tests start with `parse_`.
// 2. aggregate.rs: `record`, `query`, and then `render`.
// 3. alerts.rs.
// 4. `Agent::packet` and `serve` below.
//
// An agent must never become the problem itself. It ignores nonsense instead of
// crashing, and its memory has a limit, whatever the programs send.
// All times are milliseconds and come from the caller.
//
// Check it:  cargo run -- check observability_agent
// Stuck?     cargo run -- hint observability_agent

pub mod aggregate;
pub mod alerts;
pub mod parse;

use aggregate::Aggregator;
use alerts::{Alerts, Event, Rule};
use std::sync::{Arc, Mutex};
use tokio::net::UdpSocket;
use tokio_util::sync::CancellationToken;

pub type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;

pub struct Agent {
    pub metrics: Aggregator,
    alerts: Alerts,
    /// Lines that nobody could understand.
    pub bad_lines: u64,
}

impl Agent {
    pub fn new(max_series: usize, rules: Vec<Rule>) -> Self {
        Agent {
            metrics: Aggregator::new(max_series),
            alerts: Alerts::new(rules),
            bad_lines: 0,
        }
    }

    /// The content of one UDP packet: one or more lines. Bytes that are not
    /// UTF-8 spoil only the line they are in. Empty lines are fine, all others
    /// that can't be parsed are counted in `bad_lines`.
    pub fn packet(&mut self, now: i64, bytes: &[u8]) {
        todo!(
            "take {bytes:?} at {now}, {} bad lines so far",
            self.bad_lines
        )
    }

    /// Checks all rules. The real program calls this every few seconds.
    pub fn check_alerts(&mut self, now: i64) -> Vec<Event> {
        self.alerts.check(now, &self.metrics)
    }
}

/// Receives packets until `stop` is cancelled.
pub async fn serve(
    socket: UdpSocket,
    agent: Arc<Mutex<Agent>>,
    clock: Clock,
    stop: CancellationToken,
) {
    todo!(
        "receive on {socket:?} at {}, {} bad lines, until {stop:?}",
        clock(),
        agent.lock().unwrap().bad_lines
    )
}
