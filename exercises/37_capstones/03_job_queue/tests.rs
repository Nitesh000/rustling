use job_queue::worker::{Outcome, work_one};
use job_queue::*;
use std::cell::Cell;
use std::collections::HashSet;
use std::path::Path;

const LEASE: i64 = 30_000;

fn queue() -> Queue {
    Queue::open(Path::new(":memory:")).unwrap()
}

fn mail(payload: &str) -> NewJob {
    NewJob::new("mail", payload)
}

fn next(q: &mut Queue, now: i64) -> Option<String> {
    q.claim(now, LEASE).unwrap().map(|job| job.payload)
}

#[test]
fn a_job_is_done_once() {
    let mut q = queue();
    let id = q.enqueue(&mail("hello")).unwrap();
    let job = q.claim(0, LEASE).unwrap().unwrap();
    assert_eq!(
        job,
        Job {
            id,
            kind: "mail".into(),
            payload: "hello".into(),
            attempt: 1
        }
    );
    assert_eq!(next(&mut q, 1), None, "another worker is on it");
    assert!(q.complete(&job).unwrap());
    assert!(!q.complete(&job).unwrap(), "it is already gone");
    assert_eq!(next(&mut q, 10 * LEASE), None);
}

#[test]
fn the_order_is_priority_then_time_then_id() {
    let mut q = queue();
    for (payload, priority, run_at) in [
        ("c", 0, 50),
        ("d", 0, 60),
        ("e", 0, 60),
        ("a", 5, 70),
        ("b", 5, 80),
        ("later", 9, 101),
    ] {
        q.enqueue(&NewJob {
            priority,
            run_at,
            ..mail(payload)
        })
        .unwrap();
    }
    let order: Vec<_> = std::iter::from_fn(|| next(&mut q, 100)).collect();
    assert_eq!(order, ["a", "b", "c", "d", "e"]);
    assert_eq!(
        next(&mut q, 101).as_deref(),
        Some("later"),
        "its time has come"
    );
}

#[test]
fn a_unique_key_prevents_doubles() {
    let mut q = queue();
    let report = NewJob {
        unique_key: Some("report-monday".into()),
        ..mail("report")
    };
    let id = q.enqueue(&report).unwrap();
    q.enqueue(&mail("no key")).unwrap();
    q.enqueue(&mail("no key")).unwrap();
    assert_eq!(q.enqueue(&report).unwrap(), id, "still ready: the same job");
    let job = q.claim(0, LEASE).unwrap().unwrap();
    assert_eq!(
        (job.id, q.enqueue(&report).unwrap()),
        (id, id),
        "still running: the same job"
    );
    q.complete(&job).unwrap();
    assert_ne!(
        q.enqueue(&report).unwrap(),
        id,
        "it was done, so this is a new one"
    );
}

#[test]
fn backoff_doubles_up_to_an_hour() {
    let got: Vec<_> = [1, 2, 3, 12, 13, 64, 1_000_000].map(backoff_ms).into();
    assert_eq!(
        got,
        [1000, 2000, 4000, 2_048_000, 3_600_000, 3_600_000, 3_600_000]
    );
}

#[test]
fn a_failed_job_waits_and_comes_back_until_it_is_dead() {
    let mut q = queue();
    let id = q.enqueue(&mail("x")).unwrap();
    let mut now = 0;
    for attempt in 1..=2 {
        let job = q.claim(now, LEASE).unwrap().unwrap();
        assert_eq!(job.attempt, attempt);
        assert!(q.fail(&job, now, "server busy").unwrap());
        now += backoff_ms(attempt);
        assert_eq!(
            next(&mut q, now - 1),
            None,
            "it must wait after attempt {attempt}"
        );
        assert_eq!(q.dead_jobs().unwrap(), []);
    }
    let job = q.claim(now, LEASE).unwrap().unwrap();
    q.fail(&job, now, "no such address").unwrap();
    assert_eq!(
        next(&mut q, i64::MAX / 2),
        None,
        "three attempts are the limit"
    );
    assert_eq!(
        q.dead_jobs().unwrap(),
        [DeadJob {
            id,
            kind: "mail".into(),
            last_error: "no such address".into()
        }]
    );

    assert!(q.revive(id, now).unwrap());
    assert!(!q.revive(id, now).unwrap(), "it isn't dead any more");
    assert_eq!(
        q.claim(now, LEASE).unwrap().unwrap().attempt,
        1,
        "with all attempts again"
    );
}

#[test]
fn a_dead_job_does_not_block_its_key() {
    let mut q = queue();
    let new = NewJob {
        unique_key: Some("k".into()),
        max_attempts: 1,
        ..mail("x")
    };
    let id = q.enqueue(&new).unwrap();
    let job = q.claim(0, LEASE).unwrap().unwrap();
    q.fail(&job, 0, "broken").unwrap();
    assert_ne!(q.enqueue(&new).unwrap(), id);
    assert!(!q.revive(id, 0).unwrap(), "now a newer job has the key");
    assert_eq!(q.dead_jobs().unwrap().len(), 1);
}

#[test]
fn a_dead_worker_loses_its_job() {
    let mut q = queue();
    q.enqueue(&mail("x")).unwrap();
    let old = q.claim(0, LEASE).unwrap().unwrap();
    assert_eq!(next(&mut q, LEASE - 1), None);
    let new = q.claim(LEASE, LEASE).unwrap().expect("the lease is over");
    assert_eq!((new.id, new.attempt), (old.id, 2));

    // The old worker was only slow, and reports now.
    assert!(
        !q.complete(&old).unwrap(),
        "the job belongs to somebody else now"
    );
    assert!(!q.fail(&old, LEASE, "late").unwrap());
    assert!(!q.extend(&old, LEASE, LEASE).unwrap());
    assert!(
        q.complete(&new).unwrap(),
        "the old worker has disturbed the new one"
    );
}

#[test]
fn a_slow_worker_can_extend_its_lease() {
    let mut q = queue();
    q.enqueue(&mail("x")).unwrap();
    let job = q.claim(0, LEASE).unwrap().unwrap();
    assert!(q.extend(&job, LEASE - 1, LEASE).unwrap());
    assert_eq!(next(&mut q, 2 * LEASE - 2), None);
    assert_eq!(next(&mut q, 2 * LEASE - 1).as_deref(), Some("x"));
}

#[test]
fn a_job_that_kills_its_workers_ends_as_dead() {
    let mut q = queue();
    q.enqueue(&mail("poison")).unwrap();
    q.enqueue(&NewJob {
        priority: -1,
        ..mail("harmless")
    })
    .unwrap();
    for attempt in 0..3 {
        assert_eq!(next(&mut q, attempt * LEASE).as_deref(), Some("poison"));
    }
    assert_eq!(
        next(&mut q, 3 * LEASE).as_deref(),
        Some("harmless"),
        "after three crashes it is the turn of the others"
    );
    assert_eq!(q.dead_jobs().unwrap()[0].last_error, "lease expired");
}

#[test]
fn many_workers_never_share_a_job() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jobs.db");
    let mut q = Queue::open(&path).unwrap();
    for i in 0..60 {
        q.enqueue(&mail(&i.to_string())).unwrap();
    }
    let worker = || {
        let mut q = Queue::open(&path).unwrap();
        let mut mine = vec![];
        while let Some(job) = q.claim(0, LEASE).unwrap() {
            assert!(q.complete(&job).unwrap());
            mine.push(job.payload);
        }
        mine
    };
    let done: Vec<String> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(worker)).collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect()
    });
    assert_eq!(done.len(), 60, "some job was done twice or not at all");
    assert_eq!(done.iter().collect::<HashSet<_>>().len(), 60);
}

#[test]
fn worker_reports_the_result() {
    let mut q = queue();
    let time = Cell::new(0);
    let clock = || time.get();
    let ok = |_: &Job| Ok(());
    assert_eq!(work_one(&mut q, clock, LEASE, ok), Ok(Outcome::Idle));
    q.enqueue(&mail("x")).unwrap();
    let failed = work_one(&mut q, clock, LEASE, |job| {
        time.set(5000);
        Err(format!("{} is broken", job.payload))
    });
    assert_eq!(failed, Ok(Outcome::Failed("x is broken".into())));
    time.set(5999);
    assert_eq!(
        work_one(&mut q, clock, LEASE, ok),
        Ok(Outcome::Idle),
        "the wait begins at the end of the attempt, at 5000"
    );
    time.set(6000);
    assert_eq!(work_one(&mut q, clock, LEASE, ok), Ok(Outcome::Completed));
    time.set(i64::MAX / 2);
    assert_eq!(work_one(&mut q, clock, LEASE, ok), Ok(Outcome::Idle));
}

#[test]
fn worker_survives_a_panic() {
    let mut q = queue();
    q.enqueue(&NewJob {
        max_attempts: 1,
        ..mail("x")
    })
    .unwrap();
    q.enqueue(&NewJob {
        max_attempts: 1,
        ..mail("y")
    })
    .unwrap();
    let text = work_one(&mut q, || 0, LEASE, |_| panic!("part of the test"));
    assert_eq!(text, Ok(Outcome::Failed("panic: part of the test".into())));
    let formatted = work_one(&mut q, || 0, LEASE, |job| panic!("no {}", job.payload));
    assert_eq!(formatted, Ok(Outcome::Failed("panic: no y".into())));
    assert_eq!(q.dead_jobs().unwrap().len(), 2);
}

#[test]
fn worker_notices_that_it_was_too_slow() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jobs.db");
    let (mut q, mut other) = (Queue::open(&path).unwrap(), Queue::open(&path).unwrap());
    q.enqueue(&mail("x")).unwrap();
    let outcome = work_one(
        &mut q,
        || 0,
        LEASE,
        |_| {
            assert!(
                other.claim(LEASE, LEASE).unwrap().is_some(),
                "the lease is over, the other worker gets the job"
            );
            Ok(())
        },
    );
    assert_eq!(outcome, Ok(Outcome::LostLease));
}
