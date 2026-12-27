use std::sync::Mutex;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use crossbeam::channel::{bounded, unbounded};
use crossbeam_channels::{Ended, print_worker};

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

/// Runs a worker over queues that are filled and closed before it starts.
fn run(urgent: &[&str], normal: &[&str]) -> (Ended, Vec<String>) {
    let (urgent_tx, urgent_rx) = unbounded();
    let (normal_tx, normal_rx) = unbounded();
    let (_stop_tx, stop_rx) = bounded(1);
    urgent.iter().for_each(|j| urgent_tx.send(j.to_string()).unwrap());
    normal.iter().for_each(|j| normal_tx.send(j.to_string()).unwrap());
    drop((urgent_tx, normal_tx));
    let mut printed = Vec::new();
    let ended = print_worker(urgent_rx, normal_rx, stop_rx, |job| printed.push(job));
    (ended, printed)
}

const HANG: &str = "the worker has to return when both queues are closed and empty";

#[test]
fn urgent_jobs_come_first() {
    let (ended, printed) = in_time(|| run(&["u1", "u2"], &["n1", "n2", "n3"]), HANG);
    assert_eq!(printed, ["u1", "u2", "n1", "n2", "n3"]);
    assert_eq!(ended, Ended::AllDone);
}

#[test]
fn one_closed_queue_is_not_the_end() {
    let (ended, printed) = in_time(|| run(&[], &["n1", "n2"]), HANG);
    assert_eq!(printed, ["n1", "n2"], "`urgent` was closed, but `normal` still had jobs");
    assert_eq!(ended, Ended::AllDone);

    let (ended, printed) = in_time(|| run(&["u1"], &[]), HANG);
    assert_eq!(printed, ["u1"]);
    assert_eq!(ended, Ended::AllDone);
}

#[test]
fn stop_comes_before_all_jobs() {
    in_time(
        || {
            let (urgent_tx, urgent_rx) = unbounded();
            let (_normal_tx, normal_rx) = unbounded();
            let (stop_tx, stop_rx) = bounded(1);
            urgent_tx.send("u1".to_string()).unwrap();
            urgent_tx.send("u2".to_string()).unwrap();
            let mut printed = Vec::new();
            // The stop arrives while the first job is being printed.
            let ended = print_worker(urgent_rx.clone(), normal_rx, stop_rx, |job| {
                printed.push(job);
                stop_tx.send(()).unwrap();
            });
            assert_eq!(ended, Ended::Stopped);
            assert_eq!(printed, ["u1"], "after the stop no other job may start");
            assert_eq!(urgent_rx.len(), 1, "the waiting job stays in the queue");
        },
        HANG,
    );
}

#[test]
fn a_dropped_stop_sender_stops_too() {
    let ended = in_time(
        || {
            let (_urgent_tx, urgent_rx) = unbounded();
            let (_normal_tx, normal_rx) = unbounded();
            let (stop_tx, stop_rx) = bounded(1);
            drop(stop_tx);
            print_worker(urgent_rx, normal_rx, stop_rx, |_| {})
        },
        "the owner of `stop` is gone, so nobody could ever stop this worker",
    );
    assert_eq!(ended, Ended::Stopped);
}

#[test]
fn waits_for_jobs_that_come_later() {
    in_time(
        || {
            let (urgent_tx, urgent_rx) = bounded(0);
            let (normal_tx, normal_rx) = bounded(0);
            let (_stop_tx, stop_rx) = bounded(1);
            let (printed_tx, printed_rx) = unbounded();
            let worker = thread::spawn(move || {
                print_worker(urgent_rx, normal_rx, stop_rx, |job| printed_tx.send(job).unwrap())
            });
            // Each job is sent only after the one before was printed.
            normal_tx.send("n1".to_string()).unwrap();
            assert_eq!(printed_rx.recv().unwrap(), "n1");
            drop(normal_tx);
            urgent_tx.send("u1".to_string()).unwrap();
            assert_eq!(printed_rx.recv().unwrap(), "u1");
            drop(urgent_tx);
            assert_eq!(worker.join().unwrap(), Ended::AllDone);
        },
        HANG,
    );
}

#[test]
fn many_workers_share_the_queues() {
    in_time(
        || {
            let (urgent_tx, urgent_rx) = unbounded();
            let (normal_tx, normal_rx) = unbounded();
            let (_stop_tx, stop_rx) = bounded(1);
            let printed = Mutex::new(Vec::new());
            thread::scope(|s| {
                for _ in 0..4 {
                    let (urgent, normal) = (urgent_rx.clone(), normal_rx.clone());
                    let (stop, printed) = (stop_rx.clone(), &printed);
                    s.spawn(move || {
                        print_worker(urgent, normal, stop, |job| printed.lock().unwrap().push(job))
                    });
                }
                for i in 0..200 {
                    let queue = if i % 5 == 0 { &urgent_tx } else { &normal_tx };
                    queue.send(format!("{i:03}")).unwrap();
                }
                drop((urgent_tx, normal_tx));
            });
            let mut printed = printed.into_inner().unwrap();
            printed.sort();
            let all: Vec<_> = (0..200).map(|i| format!("{i:03}")).collect();
            assert_eq!(printed, all, "every job is printed exactly once");
        },
        HANG,
    );
}
