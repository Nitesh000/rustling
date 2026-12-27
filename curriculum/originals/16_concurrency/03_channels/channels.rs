// channels: The report that never ends
//
// Threads can send each other values through a channel. `mpsc` means "multiple
// producers, single consumer": many senders, one receiver.
//
//     let (tx, rx) = mpsc::channel();
//     let tx2 = tx.clone();          // a second sender
//     thread::spawn(move || tx2.send(1));
//     thread::spawn(move || tx.send(2));
//     for n in rx { ... }            // gets 1 and 2 in any order
//
// The `for` loop ends when the channel is closed and empty.
//
// `collect_readings` asks every sensor on a thread of its own and collects the
// answers. It compiles, all sensors answer, but the function never returns.
//
// YOUR TASK: find out what it is waiting for, and repair it.
//
// Check it:  cargo run -- check channels
// Stuck?     cargo run -- hint channels

use std::sync::mpsc;
use std::thread;

pub struct Sensor {
    pub name: String,
    pub read: fn() -> Option<i32>,
}

/// Reads all sensors at the same time. A sensor without a value (`None`) is left
/// out. The result is sorted by name.
pub fn collect_readings(sensors: Vec<Sensor>) -> Vec<(String, i32)> {
    let (tx, rx) = mpsc::channel();

    for sensor in sensors {
        let tx = tx.clone();
        thread::spawn(move || {
            if let Some(value) = (sensor.read)() {
                tx.send((sensor.name, value)).expect("the collector is gone");
            }
        });
    }

    let mut readings = Vec::new();
    for reading in rx {
        readings.push(reading);
    }
    readings.sort();
    readings
}
