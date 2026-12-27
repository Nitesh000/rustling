// count_allocations: Who asks for memory?
//
// Asking the allocator for memory costs far more than adding two numbers. In
// many slow Rust programs the first thing to look for is: who allocates, and
// how often? Growing a buffer counts too, because it asks for a bigger one.
//
//     let a = [1, 2, 3];        // on the stack: 0 allocations
//     let b = Box::new(5);      // 1 allocation
//
// counter.rs replaces the allocator of the test program and counts for real.
//
// YOUR TASK: read each function and write down how many allocations ONE call
// makes. Don't change the functions. Decide first, then run the check.
//
// Check it:  cargo run -- check count_allocations
// Stuck?     cargo run -- hint count_allocations

use std::sync::Arc;

pub const EMPTY: usize = 999; // your answer
pub fn empty() -> (Vec<u64>, String, Box<()>) {
    (Vec::new(), String::new(), Box::new(()))
}

pub const GROWING: usize = 999; // your answer
pub fn growing() -> Vec<u64> {
    let mut list = Vec::new();
    for n in 0..10 {
        list.push(n);
    }
    list
}

pub const RESERVED: usize = 999; // your answer
pub fn reserved() -> Vec<u64> {
    let mut list = Vec::with_capacity(10);
    for n in 0..10 {
        list.push(n);
    }
    list
}

pub const COLLECTED: usize = 999; // your answer
pub fn collected() -> Vec<u64> {
    (0..1000).map(|n| n * n).collect()
}

pub const CLONED: usize = 999; // your answer
pub fn cloned() -> usize {
    let names = vec!["Ada".to_string(), "Grace".to_string()];
    let copy = names.clone();
    copy.len()
}

pub const SHARED: usize = 999; // your answer
pub fn shared() -> [Arc<str>; 3] {
    let name: Arc<str> = Arc::from("Ada");
    [name.clone(), name.clone(), name]
}

pub const NEW_STRING_PER_LINE: usize = 999; // your answer
pub fn new_string_per_line() -> usize {
    let mut total = 0;
    for _ in 0..100 {
        let line = "GET /".to_string();
        total += line.len();
    }
    total
}

pub const REUSED_STRING: usize = 999; // your answer
pub fn reused_string() -> usize {
    let mut total = 0;
    let mut line = String::new();
    for _ in 0..100 {
        line.clear();
        line.push_str("GET /");
        total += line.len();
    }
    total
}
