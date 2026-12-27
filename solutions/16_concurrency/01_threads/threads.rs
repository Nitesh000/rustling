// threads: Many hands (one possible solution)

use std::thread;

/// Adds up `count(page)` over all pages. Every page gets its own thread.
pub fn count_words(pages: Vec<String>, count: fn(&str) -> usize) -> usize {
    let mut workers = Vec::new();
    for page in pages {
        // `move` gives the page to the thread, which may outlive this loop.
        workers.push(thread::spawn(move || count(&page)));
    }

    // Joining is a second loop. A `join` in the first one would wait for each
    // thread before the next one starts.
    let mut total = 0;
    for worker in workers {
        total += worker.join().expect("a counting thread panicked");
    }
    total
}
