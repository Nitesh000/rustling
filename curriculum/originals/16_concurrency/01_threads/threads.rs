// threads: Many hands
//
// `thread::spawn` starts a thread that runs next to the current one. It returns
// a handle, and `join` waits for the thread and hands over its result:
//
//     let worker = thread::spawn(|| 6 * 7);
//     // both threads run here
//     let answer = worker.join().unwrap();   // 42
//
// Nobody knows how long a new thread will live. So it may not borrow local
// variables of the function that started it: it has to own what it uses.
//
// `count_words` counts the words of every page, with one thread for each page.
//
// YOUR TASK: first make it compile. Then run the tests: they check that all
// pages are really counted at the same time.
//
// Check it:  cargo run -- check threads
// Stuck?     cargo run -- hint threads

use std::thread;

/// Adds up `count(page)` over all pages. Every page gets its own thread.
pub fn count_words(pages: Vec<String>, count: fn(&str) -> usize) -> usize {
    let mut total = 0;
    for page in pages {
        let worker = thread::spawn(|| count(&page));
        total += worker.join().expect("a counting thread panicked");
    }
    total
}
