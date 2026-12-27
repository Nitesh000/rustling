// mini_executor: Build your own runtime
//
// An executor is a loop around `poll`. The art is to poll only when it is worth
// it, and to sleep otherwise. You need a `Waker` for that, and the easiest way to
// get one is the trait `std::task::Wake`:
//
//     impl Wake for MyType {
//         fn wake(self: Arc<Self>) { /* make sure that the task is polled again */ }
//     }
//     let waker = Waker::from(Arc::new(my_value));
//     let mut cx = Context::from_waker(&waker);
//
// YOUR TASK: write two executors.
//
// 1. `block_on` runs one future on the current thread. While the future is
//    pending, the thread sleeps with `thread::park()`. The waker wakes it with
//    `unpark()`. (If `unpark` comes first, the next `park` returns immediately, so
//    no wake-up can be lost.)
//
// 2. `Executor` runs many tasks on one thread. A channel is the queue of tasks
//    that want to be polled. Waking a task means: put it into the queue. If it is
//    in the queue already, once is enough.
//
// Check it:  cargo run -- check mini_executor
// Stuck?     cargo run -- hint mini_executor

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::task::Wake;

/// Runs a future to its end and returns the result.
pub fn block_on<F: Future>(future: F) -> F::Output {
    // TODO
    let _ = future;
    todo!("poll, and park while the future is pending")
}

struct Task {
    /// The work, or `None` when it is finished.
    future: Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>,
    /// Is the task in the queue right now?
    queued: AtomicBool,
    queue: Sender<Arc<Task>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        // TODO: put the task into the queue, unless it is there already
        let _ = (&self.queued, &self.queue);
    }
}

pub struct Executor {
    sender: Sender<Arc<Task>>,
    queue: Receiver<Arc<Task>>,
    unfinished: usize,
}

impl Executor {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let (sender, queue) = mpsc::channel();
        Self { sender, queue, unfinished: 0 }
    }

    /// Adds a task. It doesn't run before `run` is called.
    pub fn spawn(&mut self, future: impl Future<Output = ()> + Send + 'static) {
        let task = Arc::new(Task {
            future: Mutex::new(Some(Box::pin(future))),
            queued: AtomicBool::new(false),
            queue: self.sender.clone(),
        });
        self.unfinished += 1;
        task.wake(); // every task needs a first poll
    }

    /// Runs all tasks and returns when the last one is finished. Tasks that can go
    /// on are polled in the order in which they were woken.
    pub fn run(mut self) {
        while self.unfinished > 0 {
            // TODO
            let task = self.queue.recv().expect("we own a sender ourselves");
            self.unfinished -= 1;
            *task.future.lock().unwrap() = None;
            todo!("poll the task")
        }
    }
}
