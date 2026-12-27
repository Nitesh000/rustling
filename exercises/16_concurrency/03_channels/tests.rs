use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use channels::{Sensor, collect_readings};

/// Runs `work` on a thread of its own, so that a hang fails the test instead of
/// freezing it.
fn in_time<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, why: &str) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || tx.send(work()));
    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => panic!("still not finished after 3 seconds: {why}"),
        Err(RecvTimeoutError::Disconnected) => panic!("the code panicked, see the message above"),
    }
}

fn sensor(name: &str, read: fn() -> Option<i32>) -> Sensor {
    Sensor { name: name.to_string(), read }
}

const HANG: &str = "the loop over the receiver ends when the last sender is dropped. \
    Which sender is still alive?";

#[test]
fn collects_every_sensor() {
    let readings = in_time(
        || collect_readings(vec![sensor("roof", || Some(31)), sensor("cellar", || Some(12))]),
        HANG,
    );
    assert_eq!(readings, [("cellar".to_string(), 12), ("roof".to_string(), 31)]);
}

#[test]
fn a_silent_sensor_is_left_out() {
    // Counting messages up to the number of sensors would hang here.
    let readings = in_time(
        || collect_readings(vec![sensor("attic", || None), sensor("roof", || Some(30))]),
        "one sensor sent nothing, and that must not block the report",
    );
    assert_eq!(readings, [("roof".to_string(), 30)]);
}

#[test]
fn no_sensors() {
    assert_eq!(in_time(|| collect_readings(Vec::new()), HANG), []);
}

#[test]
fn a_slow_sensor_is_waited_for() {
    fn slow() -> Option<i32> {
        thread::sleep(Duration::from_millis(50));
        Some(7)
    }
    let readings =
        in_time(|| collect_readings(vec![sensor("slow", slow), sensor("fast", || Some(1))]), HANG);
    assert_eq!(readings.len(), 2, "the slow sensor is missing: {readings:?}");
}
