// queues_heaps: The right list for the job
//
// `Vec` is the right list most of the time. Two jobs make it slow:
//
// Taking from the front. `remove(0)` moves all other elements one step. A
// `VecDeque` is a ring that is fast at both ends: `push_back`, `push_front`,
// `pop_front`.
//
// Taking the smallest or largest again and again. A `BinaryHeap` always knows
// its LARGEST element: `push`, `pop`, `peek`. To get the smallest, wrap the
// elements in `Reverse`, which turns every comparison around:
//
//     heap.push(Reverse((9, "nine")));
//     heap.push(Reverse((2, "two")));
//     let Some(Reverse((number, text))) = heap.pop() ...    // 2, "two"
//
// Tuples compare their first part, and only in a draw the next one.
//
// YOUR TASK: the code below is correct, but the office got bigger and it is
// far too slow. Choose better types for the two fields, and change the methods
// so that they use them well.
//
// Check it:  cargo run -- check queues_heaps
// Stuck?     cargo run -- hint queues_heaps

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
    jobs: Vec<Job>,
}

impl Printer {
    pub fn add(&mut self, job: Job) {
        self.jobs.push(job);
    }

    /// This job is printed next.
    pub fn add_urgent(&mut self, job: Job) {
        self.jobs.insert(0, job);
    }

    pub fn take_next(&mut self) -> Option<Job> {
        if self.jobs.is_empty() { None } else { Some(self.jobs.remove(0)) }
    }
}

/// Knows which task has to be done first.
#[derive(Default)]
pub struct Deadlines {
    /// Day and name.
    tasks: Vec<(u32, String)>,
}

impl Deadlines {
    pub fn add(&mut self, day: u32, name: &str) {
        self.tasks.push((day, name.to_string()));
    }

    /// Takes out the task with the earliest day. On the same day, the names
    /// decide, from A to Z.
    pub fn take_next(&mut self) -> Option<(u32, String)> {
        let mut best = 0;
        for i in 1..self.tasks.len() {
            if self.tasks[i] < self.tasks[best] {
                best = i;
            }
        }
        if self.tasks.is_empty() { None } else { Some(self.tasks.remove(best)) }
    }
}
