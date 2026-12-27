// observability_agent: Capstone: a monitoring agent (one possible solution)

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
        for line in bytes.split(|b| *b == b'\n') {
            let line = line.trim_ascii();
            if line.is_empty() {
                continue;
            }
            match std::str::from_utf8(line).ok().and_then(parse::parse_line) {
                Some(sample) => self.metrics.record(now, sample),
                None => self.bad_lines += 1,
            }
        }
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
    // The biggest possible packet. With a smaller buffer the rest would be
    // thrown away without a word.
    let mut buf = vec![0; 65_536];
    loop {
        tokio::select! {
            () = stop.cancelled() => return,
            received = socket.recv_from(&mut buf) => match received {
                Ok((len, _)) => agent.lock().unwrap().packet(clock(), &buf[..len]),
                // Windows reports here that some earlier packet of ours was
                // not delivered. That is no reason to stop.
                Err(e) => eprintln!("receive: {e}"),
            },
        }
    }
}
