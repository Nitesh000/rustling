// job_queue: Capstone: background jobs
//
// Sending an e-mail takes two seconds and fails now and then. The user must not
// wait for it, so the web server only writes a job into a queue. Workers take
// the jobs out and do them in the background. The queue is a table in the
// database, which is good enough for most companies.
//
// A worker can die at any time. So it doesn't remove a job when it starts, but
// gets a lease, the right to work on it for some time. If it doesn't report
// back in time, another worker gets the job. A job is therefore done at least
// once, and sometimes twice.
//
//     enqueue --> ready --claim--> running --complete--> (deleted)
//                   ^                 |
//                   +--fail, or the lease is over, attempts left
//                                     |
//                                     +--no attempts left--> dead
//
// The files:
//
//     job_queue.rs   the queue
//     worker.rs      takes one job and runs a function on it
//
// YOUR TASK: fill in every `todo!()`. Suggested order:
//
// 1. `enqueue`, then `claim` for ready jobs, then `complete`.
// 2. `fail` with the waiting time, `dead_jobs`, `revive`.
// 3. `claim` for jobs whose lease is over, and `extend`.
// 4. worker.rs.
//
// All times are milliseconds and come from the caller.
//
// Check it:  cargo run -- check job_queue
// Stuck?     cargo run -- hint job_queue

pub mod worker;

use rusqlite::{Connection, Result};
use std::path::Path;
use std::time::Duration;

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS jobs (
        id           INTEGER PRIMARY KEY AUTOINCREMENT,
        kind         TEXT NOT NULL,
        payload      TEXT NOT NULL,
        priority     INTEGER NOT NULL,
        run_at       INTEGER NOT NULL,
        unique_key   TEXT,
        max_attempts INTEGER NOT NULL,
        state        TEXT NOT NULL DEFAULT 'ready' CHECK (state IN ('ready', 'running', 'dead')),
        attempt      INTEGER NOT NULL DEFAULT 0,
        lease_until  INTEGER,
        last_error   TEXT
    );
    -- Dead jobs don't count, so that the same work can be ordered again.
    CREATE UNIQUE INDEX IF NOT EXISTS one_per_key ON jobs (unique_key) WHERE state <> 'dead';
    CREATE INDEX IF NOT EXISTS next_job ON jobs (state, priority DESC, run_at, id);
";

#[derive(Debug, Clone)]
pub struct NewJob {
    pub kind: String,
    pub payload: String,
    /// Higher ones first.
    pub priority: i64,
    /// Not before this moment.
    pub run_at: i64,
    /// While a job with this key is ready or running, no second one is added.
    pub unique_key: Option<String>,
    pub max_attempts: i64,
}

impl NewJob {
    pub fn new(kind: &str, payload: &str) -> Self {
        NewJob {
            kind: kind.into(),
            payload: payload.into(),
            priority: 0,
            run_at: 0,
            unique_key: None,
            max_attempts: 3,
        }
    }
}

/// A job that belongs to a worker, as long as the lease is valid.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub id: i64,
    pub kind: String,
    pub payload: String,
    /// 1 for the first attempt. It also proves who owns the job: when somebody
    /// else gets it, the number in the database is higher.
    pub attempt: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeadJob {
    pub id: i64,
    pub kind: String,
    pub last_error: String,
}

/// The wait after a failed attempt: 1 s, 2 s, 4 s, ... and at most one hour.
/// The first attempt has the number 1.
pub fn backoff_ms(attempt: i64) -> i64 {
    todo!("the wait after attempt {attempt}")
}

pub struct Queue {
    conn: Connection,
}

impl Queue {
    /// Several processes may open the same file.
    pub fn open(path: &Path) -> Result<Queue> {
        let conn = Connection::open(path)?;
        // If another worker is writing, wait for it instead of failing.
        conn.busy_timeout(Duration::from_secs(10))?;
        conn.execute_batch(SCHEMA)?;
        Ok(Queue { conn })
    }

    /// Adds a job and returns its id. If there is already a ready or running
    /// job with the same unique key, nothing is added, and the id is the one of
    /// that job.
    pub fn enqueue(&mut self, job: &NewJob) -> Result<i64> {
        todo!("add {job:?} to {:?}", self.conn)
    }

    /// Takes the next job and leases it until `now + lease_ms`. Candidates are
    /// ready jobs whose `run_at` has come, and running jobs whose lease is over
    /// (`lease_until <= now`): their worker is dead or stuck. Order: the
    /// highest priority, then the earliest `run_at`, then the lowest id.
    ///
    /// Every claim counts as an attempt. A running job whose lease is over and
    /// that has no attempt left becomes dead, with the error "lease expired".
    /// Otherwise a job that crashes its worker would do so for ever.
    pub fn claim(&mut self, now: i64, lease_ms: i64) -> Result<Option<Job>> {
        todo!("claim at {now} for {lease_ms} from {:?}", self.conn)
    }

    /// The job is done and is removed. Returns false if it does not belong to
    /// this worker any more, because the lease was over and somebody else got
    /// the job. Then nothing changes. The same is true for `fail` and `extend`.
    /// (A lease that is over does no harm as long as nobody has taken the job.)
    pub fn complete(&mut self, job: &Job) -> Result<bool> {
        todo!("remove {job:?}")
    }

    /// The attempt has failed. The job becomes ready again after
    /// `backoff_ms(attempt)`, or dead if this was the last attempt.
    pub fn fail(&mut self, job: &Job, now: i64, error: &str) -> Result<bool> {
        todo!("{job:?} failed at {now}: {error}")
    }

    /// A worker that needs longer calls this from time to time. The lease then
    /// ends at `now + lease_ms`.
    pub fn extend(&mut self, job: &Job, now: i64, lease_ms: i64) -> Result<bool> {
        todo!("extend {job:?} at {now} by {lease_ms}")
    }

    /// Jobs that need a human, by id.
    pub fn dead_jobs(&self) -> Result<Vec<DeadJob>> {
        todo!("list the dead jobs of {:?}", self.conn)
    }

    /// The bug is repaired: a dead job gets all of its attempts again, from
    /// `now` on. Returns false if there is no such dead job, or if another job
    /// with its unique key has been added in the meantime.
    pub fn revive(&mut self, id: i64, now: i64) -> Result<bool> {
        todo!("revive {id} at {now}")
    }
}
