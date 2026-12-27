use std::time::{Duration, Instant};

use queues_heaps::{Deadlines, Job, Printer};

fn job(id: u64) -> Job {
    Job { id, pages: 3, copies: 1, user: 42 }
}

#[test]
fn first_come_first_served() {
    let mut p = Printer::default();
    p.add(job(1));
    p.add(job(2));
    assert_eq!(p.take_next(), Some(job(1)));
    p.add(job(3));
    assert_eq!(p.take_next(), Some(job(2)));
    assert_eq!(p.take_next(), Some(job(3)));
    assert_eq!(p.take_next(), None);
}

#[test]
fn urgent_jobs_come_next() {
    let mut p = Printer::default();
    p.add(job(1));
    p.add_urgent(job(9));
    assert_eq!(p.take_next(), Some(job(9)), "an urgent job goes to the front");
    assert_eq!(p.take_next(), Some(job(1)));
}

#[test]
fn the_earliest_deadline_comes_first() {
    let mut d = Deadlines::default();
    d.add(20, "report");
    d.add(5, "taxes");
    d.add(5, "call Ada");
    assert_eq!(d.take_next(), Some((5, "call Ada".to_string())), "same day: the names decide");
    d.add(1, "party");
    assert_eq!(d.take_next(), Some((1, "party".to_string())), "a task that was added later can be more urgent");
    assert_eq!(d.take_next(), Some((5, "taxes".to_string())));
    assert_eq!(d.take_next(), Some((20, "report".to_string())));
    assert_eq!(d.take_next(), None);
}

/// Small steps, so that slow code is stopped early instead of running forever.
fn within(limit: Duration, what: &str, start: Instant) {
    assert!(start.elapsed() < limit, "{what} took longer than {limit:?}. Which operation walks through the whole list?");
}

#[test]
fn many_print_jobs_are_fast() {
    const JOBS: u64 = 300_000;
    let start = Instant::now();
    let mut p = Printer::default();
    for id in 0..JOBS {
        p.add(job(id));
    }
    for id in 0..JOBS {
        assert_eq!(p.take_next().map(|j| j.id), Some(id));
        within(Duration::from_secs(3), "printing 300,000 jobs", start);
    }
}

#[test]
fn many_deadlines_are_fast() {
    const TASKS: u32 = 90_000;
    let mut d = Deadlines::default();
    let start = Instant::now();
    for i in 0..TASKS {
        // 7919 is a prime number, so this visits every day once, in a wild order.
        d.add(i * 7919 % TASKS, "task");
    }
    for day in 0..TASKS {
        assert_eq!(d.take_next().map(|t| t.0), Some(day));
        within(Duration::from_secs(3), "sorting out 90,000 deadlines", start);
    }
}
