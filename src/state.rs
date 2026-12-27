//! Remembers the learner's progress in `.rustling/progress.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::course::{Course, Exercise};

const DAY: i64 = 24 * 60 * 60;

/// Solved exercises come back for review after this many days.
const REVIEW_AFTER: [i64; 4] = [3, 7, 21, 60];

/// What we remember about one exercise. Times are seconds since 1970.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub solved_at: Option<i64>,
    pub attempts: u32,
    /// Hints shown so far.
    pub hints: usize,
    /// Looked at the solution before solving.
    pub peeked: bool,
    pub xp: u32,
    /// Finished reviews, and when the last one was.
    pub reviews: usize,
    pub reviewed_at: Option<i64>,
    /// Started over to practise again, and not solved again yet.
    pub reviewing: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub current: String,
    /// Set when solving an exercise already moved `current` to the next one.
    pub advanced: bool,
    pub exercises: BTreeMap<String, Record>,
    /// Days with at least one solved exercise, counted from 1970.
    pub days: BTreeSet<i64>,
    #[serde(skip)]
    path: PathBuf,
    /// A fixed clock for tests.
    #[serde(skip)]
    pub clock: Option<i64>,
}

/// What a passed check meant for the progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solved {
    First(u32),
    Review,
    Again,
}

impl State {
    pub fn load(root: &Path) -> Result<State> {
        let path = root.join(".rustling/progress.json");
        let mut state = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str::<State>(&text).with_context(|| {
                format!(
                    "your progress file {} is damaged. Repair it, or delete it to start over",
                    path.display()
                )
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => State::default(),
            Err(e) => return Err(e).with_context(|| format!("can't read {}", path.display())),
        };
        state.path = path;
        Ok(state)
    }

    /// Writes a new file and renames it, so a crash can't destroy the old one.
    pub fn save(&self) -> Result<()> {
        if self.path.as_os_str().is_empty() {
            return Ok(()); // a demo or a test
        }
        let write = || -> Result<()> {
            std::fs::create_dir_all(self.path.parent().expect("the path has a folder"))?;
            let tmp = self.path.with_extension("json.tmp");
            std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
            Ok(std::fs::rename(tmp, &self.path)?)
        };
        write().with_context(|| format!("can't save your progress to {}", self.path.display()))
    }

    pub fn now(&self) -> i64 {
        self.clock.unwrap_or_else(|| {
            SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
        })
    }

    pub fn get(&self, id: &str) -> Option<&Record> {
        self.exercises.get(id)
    }

    pub fn record(&mut self, id: &str) -> &mut Record {
        self.exercises.entry(id.to_string()).or_default()
    }

    pub fn solved(&self, id: &str) -> bool {
        self.get(id).is_some_and(|r| r.solved_at.is_some())
    }

    /// Solved, and not being practised again right now: the solution may be shown.
    pub fn may_see_solution(&self, id: &str) -> bool {
        self.get(id).is_some_and(|r| r.peeked || r.solved_at.is_some() && !r.reviewing)
    }

    /// What solving the exercise is worth now. Hints are free.
    pub fn reward(&self, e: &Exercise) -> u32 {
        let xp = u32::from(e.level) * 10;
        if self.get(&e.id).is_some_and(|r| r.peeked) { xp / 2 } else { xp }
    }

    pub fn mark_solved(&mut self, e: &Exercise) -> Solved {
        let (now, xp) = (self.now(), self.reward(e));
        let r = self.record(&e.id);
        let result = if r.solved_at.is_none() {
            r.solved_at = Some(now);
            r.xp = xp;
            Solved::First(xp)
        } else if r.reviewing {
            r.reviewing = false;
            r.reviews += 1;
            r.reviewed_at = Some(now);
            Solved::Review
        } else {
            return Solved::Again;
        };
        self.days.insert(day(now));
        result
    }

    /// Call after the files went back to the start. Nobody loses XP for practising.
    pub fn start_over(&mut self, id: &str) {
        let r = self.record(id);
        r.hints = 0;
        r.reviewing = r.solved_at.is_some();
        self.current = id.to_string();
        self.advanced = false;
    }

    /// When a solved exercise should be practised again.
    pub fn due_at(&self, id: &str) -> Option<i64> {
        let r = self.get(id)?;
        let last = r.reviewed_at.or(r.solved_at)?;
        Some(last + REVIEW_AFTER.get(r.reviews)? * DAY)
    }

    pub fn is_due(&self, id: &str) -> bool {
        self.due_at(id).is_some_and(|t| t <= self.now())
    }

    /// Exercises due for review, the most overdue first.
    pub fn due<'a>(&self, c: &'a Course) -> Vec<&'a Exercise> {
        let mut due: Vec<_> = c.exercises.iter().filter(|e| self.is_due(&e.id)).collect();
        due.sort_by_key(|e| self.due_at(&e.id));
        due
    }

    /// The exercise being worked on, or else the first unsolved one.
    pub fn current_exercise<'a>(&self, c: &'a Course) -> &'a Exercise {
        c.exercises
            .iter()
            .find(|e| e.id == self.current)
            .or_else(|| self.next_unsolved(c, None))
            .unwrap_or(&c.exercises[0])
    }

    /// The next unsolved exercise after this one, going back to skipped ones at the end.
    pub fn next_unsolved<'a>(
        &self,
        c: &'a Course,
        after: Option<&Exercise>,
    ) -> Option<&'a Exercise> {
        let start = after.map_or(0, |e| e.number);
        let all = c.exercises.iter();
        all.clone().skip(start).chain(all.take(start)).find(|e| !self.solved(&e.id))
    }

    pub fn solved_in(&self, list: &[Exercise]) -> usize {
        list.iter().filter(|e| self.solved(&e.id)).count()
    }

    pub fn xp(&self) -> u32 {
        self.exercises.values().map(|r| r.xp).sum()
    }

    /// Days in a row with a solved exercise, up to today or yesterday.
    pub fn streak(&self) -> usize {
        let today = day(self.now());
        let last = if self.days.contains(&today) { today } else { today - 1 };
        (0..).take_while(|n| self.days.contains(&(last - n))).count()
    }
}

/// The learner's calendar day, counted from 1970.
pub fn day(time: i64) -> i64 {
    (time + utc_offset()).div_euclid(DAY)
}

/// Seconds east of UTC. The standard library doesn't know time zones, so ask
/// `date`. Where that doesn't exist the day starts at midnight UTC.
fn utc_offset() -> i64 {
    static OFFSET: OnceLock<i64> = OnceLock::new();
    *OFFSET.get_or_init(|| {
        if cfg!(any(windows, test)) {
            return 0;
        }
        let out = std::process::Command::new("date").arg("+%z").output();
        let text =
            out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        parse_offset(&text).unwrap_or(0)
    })
}

/// `+0530` is 19800 seconds.
fn parse_offset(s: &str) -> Option<i64> {
    let n: i64 = s.parse().ok()?;
    Some((n / 100 * 60 + n % 100) * 60)
}

/// `27 Dec 2026`
pub fn date(time: i64) -> String {
    // Howard Hinnant's algorithm: years that begin in March put the leap day last.
    let z = day(time) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = (mp + 2) % 12;
    let year = yoe + era * 400 + i64::from(month < 2);
    let names =
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {} {year}", doy - (153 * mp + 2) / 5 + 1, names[month as usize])
}

/// Ranks by percentage of the course.
const RANKS: [(usize, &str); 11] = [
    (0, "Curious Crab"),
    (3, "Tide Pool Explorer"),
    (8, "Borrow Checker's Friend"),
    (15, "Ownership Apprentice"),
    (25, "Trait Tinkerer"),
    (36, "Fearless Threader"),
    (48, "Async Navigator"),
    (60, "Crate Captain"),
    (74, "Systems Shaper"),
    (88, "Principal Rustacean"),
    (100, "Industry Expert"),
];

pub fn rank(solved: usize, total: usize) -> &'static str {
    let reached = |at: &usize| solved * 100 >= at * total;
    RANKS.iter().rfind(|(at, _)| reached(at)).map_or(RANKS[0].1, |r| r.1)
}

/// The next rank, and how many exercises are missing.
pub fn next_rank(solved: usize, total: usize) -> Option<(&'static str, usize)> {
    let (at, name) = RANKS.iter().find(|(at, _)| solved * 100 < at * total)?;
    Some((name, (at * total).div_ceil(100) - solved))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::tests::demo;

    fn state(clock: i64) -> State {
        State { clock: Some(clock), ..State::default() }
    }

    #[test]
    fn xp_counts_once_and_peeking_halves_it() {
        let c = demo();
        let mut s = state(0);
        let e = &c.exercises[0];
        s.record(&e.id).hints = 3;
        assert_eq!(s.mark_solved(e), Solved::First(10));
        assert_eq!(s.mark_solved(e), Solved::Again);
        s.record(&c.exercises[1].id).peeked = true;
        s.mark_solved(&c.exercises[1]);
        assert_eq!(s.xp(), 10 + u32::from(c.exercises[1].level) * 5);
    }

    #[test]
    fn next_goes_back_to_what_was_skipped() {
        let c = demo();
        let mut s = state(0);
        let last = c.exercises.last().unwrap();
        s.mark_solved(last);
        assert_eq!(s.next_unsolved(&c, Some(last)).unwrap().id, c.exercises[0].id);
        for e in &c.exercises {
            s.mark_solved(e);
        }
        assert!(s.next_unsolved(&c, None).is_none());
        assert_eq!(rank(s.solved_in(&c.exercises), c.exercises.len()), "Industry Expert");
    }

    #[test]
    fn reviews_come_at_growing_intervals() {
        let c = demo();
        let e = &c.exercises[0];
        let mut s = state(0);
        s.mark_solved(e);
        for days in REVIEW_AFTER {
            let start = s.now();
            s.clock = Some(start + days * DAY - 1);
            assert!(s.due(&c).is_empty());
            s.clock = Some(start + days * DAY);
            assert_eq!(s.due(&c).len(), 1);
            s.start_over(&e.id);
            assert!(s.solved(&e.id) && !s.may_see_solution(&e.id));
            assert_eq!(s.mark_solved(e), Solved::Review);
        }
        s.clock = Some(i64::MAX / 2);
        assert!(s.due(&c).is_empty());
        assert_eq!(s.xp(), 10);
    }

    #[test]
    fn a_streak_survives_until_tomorrow_night() {
        let mut s = state(10 * DAY);
        s.days = [6, 8, 9].into();
        assert_eq!(s.streak(), 2);
        s.days.insert(10);
        assert_eq!(s.streak(), 3);
        s.clock = Some(12 * DAY);
        assert_eq!(s.streak(), 0);
    }

    #[test]
    fn dates_and_offsets() {
        assert_eq!(date(0), "1 Jan 1970");
        assert_eq!(date(951_782_400), "29 Feb 2000");
        assert_eq!(date(1_798_329_600), "27 Dec 2026");
        assert_eq!(parse_offset("+0530"), Some(19_800));
        assert_eq!(parse_offset("-0330"), Some(-12_600));
    }

    #[test]
    fn ranks_climb() {
        assert_eq!(rank(0, 300), "Curious Crab");
        assert_eq!(next_rank(0, 300), Some(("Tide Pool Explorer", 9)));
        assert_eq!(next_rank(300, 300), None);
    }

    #[test]
    fn saves_and_loads() {
        let dir = std::env::temp_dir().join(format!("rustling-state-{}", std::process::id()));
        let c = demo();
        let mut s = State::load(&dir).unwrap();
        s.mark_solved(&c.exercises[0]);
        s.save().unwrap();
        assert_eq!(State::load(&dir).unwrap().xp(), 10);
        std::fs::write(dir.join(".rustling/progress.json"), "{oops").unwrap();
        assert!(State::load(&dir).unwrap_err().to_string().contains("damaged"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
