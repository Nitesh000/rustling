// queues_heaps: The right list for the job (one possible solution)

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub id: u64,
    pub pages: u64,
    pub copies: u64,
    pub user: u64,
}

/// Prints jobs in the order in which they arrive.
#[derive(Default)]
pub struct Printer {
    jobs: VecDeque<Job>,
}

impl Printer {
    pub fn add(&mut self, job: Job) {
        self.jobs.push_back(job);
    }

    /// This job is printed next.
    pub fn add_urgent(&mut self, job: Job) {
        self.jobs.push_front(job);
    }

    pub fn take_next(&mut self) -> Option<Job> {
        self.jobs.pop_front()
    }
}

/// Knows which task has to be done first.
#[derive(Default)]
pub struct Deadlines {
    /// Day and name. `Reverse` puts the earliest day on top of the heap.
    tasks: BinaryHeap<Reverse<(u32, String)>>,
}

impl Deadlines {
    pub fn add(&mut self, day: u32, name: &str) {
        self.tasks.push(Reverse((day, name.to_string())));
    }

    /// Takes out the task with the earliest day. On the same day, the names
    /// decide, from A to Z.
    pub fn take_next(&mut self) -> Option<(u32, String)> {
        // A heap finds its top at once and needs about log2(n) steps to repair
        // itself after a `pop`: 15 steps for 30,000 tasks, not 30,000.
        let Reverse(task) = self.tasks.pop()?;
        Some(task)
    }
}
