// channels: The report that never ends (one possible solution)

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

    // The threads only own clones. A channel closes when its last sender is gone,
    // and the last one was ours: the loop below waited for a message that only
    // this function could have sent.
    drop(tx);

    let mut readings = Vec::new();
    for reading in rx {
        readings.push(reading);
    }
    readings.sort();
    readings
}
