// job_queue: Capstone: background jobs (one possible solution)

pub mod worker;

use rusqlite::{Connection, OptionalExtension, Result, Row, params};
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
    let doublings = attempt.clamp(1, 20) - 1; // 2^19 s is already more than the limit
    (1000 << doublings).min(3_600_000)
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
        // IMMEDIATE takes the write lock at the start. A transaction that begins
        // with reading and then writes can fail without any waiting.
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let added = tx.execute(
            "INSERT INTO jobs (kind, payload, priority, run_at, unique_key, max_attempts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT DO NOTHING",
            params![
                job.kind,
                job.payload,
                job.priority,
                job.run_at,
                job.unique_key,
                job.max_attempts
            ],
        )?;
        let id = if added == 1 {
            tx.last_insert_rowid()
        } else {
            let sql = "SELECT id FROM jobs WHERE unique_key = ?1 AND state <> 'dead'";
            tx.query_row(sql, [&job.unique_key], |row| row.get(0))?
        };
        tx.commit()?;
        Ok(id)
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
        self.conn.execute(
            "UPDATE jobs SET state = 'dead', last_error = 'lease expired'
             WHERE state = 'running' AND lease_until <= ?1 AND attempt >= max_attempts",
            [now],
        )?;
        // One statement: choosing and marking can't be separated by another
        // worker. That is the heart of the whole queue.
        let sql = "
            UPDATE jobs SET state = 'running', attempt = attempt + 1, lease_until = ?1 + ?2
            WHERE id = (
                SELECT id FROM jobs
                WHERE (state = 'ready' AND run_at <= ?1) OR (state = 'running' AND lease_until <= ?1)
                ORDER BY priority DESC, run_at, id
                LIMIT 1
            )
            RETURNING id, kind, payload, attempt";
        let job = |row: &Row| {
            Ok(Job {
                id: row.get(0)?,
                kind: row.get(1)?,
                payload: row.get(2)?,
                attempt: row.get(3)?,
            })
        };
        self.conn
            .query_row(sql, params![now, lease_ms], job)
            .optional()
    }

    /// The job is done and is removed. Returns false if it does not belong to
    /// this worker any more, because the lease was over and somebody else got
    /// the job. Then nothing changes. The same is true for `fail` and `extend`.
    /// (A lease that is over does no harm as long as nobody has taken the job.)
    pub fn complete(&mut self, job: &Job) -> Result<bool> {
        let sql = "DELETE FROM jobs WHERE id = ?1 AND attempt = ?2 AND state = 'running'";
        Ok(self.conn.execute(sql, [job.id, job.attempt])? == 1)
    }

    /// The attempt has failed. The job becomes ready again after
    /// `backoff_ms(attempt)`, or dead if this was the last attempt.
    pub fn fail(&mut self, job: &Job, now: i64, error: &str) -> Result<bool> {
        let changed = self.conn.execute(
            "UPDATE jobs SET
                 state = CASE WHEN attempt >= max_attempts THEN 'dead' ELSE 'ready' END,
                 run_at = ?3, last_error = ?4, lease_until = NULL
             WHERE id = ?1 AND attempt = ?2 AND state = 'running'",
            params![job.id, job.attempt, now + backoff_ms(job.attempt), error],
        )?;
        Ok(changed == 1)
    }

    /// A worker that needs longer calls this from time to time. The lease then
    /// ends at `now + lease_ms`.
    pub fn extend(&mut self, job: &Job, now: i64, lease_ms: i64) -> Result<bool> {
        let sql = "UPDATE jobs SET lease_until = ?3
                   WHERE id = ?1 AND attempt = ?2 AND state = 'running'";
        Ok(self
            .conn
            .execute(sql, [job.id, job.attempt, now + lease_ms])?
            == 1)
    }

    /// Jobs that need a human, by id.
    pub fn dead_jobs(&self) -> Result<Vec<DeadJob>> {
        let sql = "SELECT id, kind, last_error FROM jobs WHERE state = 'dead' ORDER BY id";
        let mut query = self.conn.prepare(sql)?;
        let jobs = query.query_map([], |row| {
            Ok(DeadJob {
                id: row.get(0)?,
                kind: row.get(1)?,
                last_error: row.get(2)?,
            })
        })?;
        jobs.collect()
    }

    /// The bug is repaired: a dead job gets all of its attempts again, from
    /// `now` on. Returns false if there is no such dead job, or if another job
    /// with its unique key has been added in the meantime.
    pub fn revive(&mut self, id: i64, now: i64) -> Result<bool> {
        // OR IGNORE: the unique index refuses a second living job with the
        // same key, and then the row is left alone.
        let sql = "UPDATE OR IGNORE jobs SET state = 'ready', attempt = 0, run_at = ?2
                   WHERE id = ?1 AND state = 'dead'";
        Ok(self.conn.execute(sql, [id, now])? == 1)
    }
}
