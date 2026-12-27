// mini_executor: Build your own runtime (one possible solution)

use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct Unpark(Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Runs a future to its end and returns the result.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
        // `park` may return without a reason. The loop just polls once more.
        thread::park();
    }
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
        // `swap` answers "was it there?" and marks it in one step, so two threads
        // can't both add the task.
        if !self.queued.swap(true, Ordering::AcqRel) {
            // Fails when the executor is gone. Then there is nothing to run.
            let _ = self.queue.send(self.clone());
        }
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
            // Sleeps while no task can go on.
            let task = self.queue.recv().expect("we own a sender ourselves");

            // Before the poll, not after it! A wake-up during the poll must put the
            // task into the queue again, or it would be lost.
            task.queued.store(false, Ordering::Release);

            let waker = Waker::from(task.clone());
            let mut cx = Context::from_waker(&waker);
            let mut slot = task.future.lock().unwrap();
            // A late wake-up can bring back a task that is finished already.
            if let Some(future) = slot.as_mut()
                && future.as_mut().poll(&mut cx).is_ready()
            {
                *slot = None;
                self.unfinished -= 1;
            }
        }
    }
}
