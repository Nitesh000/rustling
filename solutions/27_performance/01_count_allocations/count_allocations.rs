// count_allocations: Who asks for memory? (one possible solution)

use std::sync::Arc;

pub const EMPTY: usize = 0; // an empty Vec or String has no buffer yet, and () has no size
pub fn empty() -> (Vec<u64>, String, Box<()>) {
    (Vec::new(), String::new(), Box::new(()))
}

pub const GROWING: usize = 3; // room for 4, then 8, then 16: the capacity doubles
pub fn growing() -> Vec<u64> {
    let mut list = Vec::new();
    for n in 0..10 {
        list.push(n);
    }
    list
}

pub const RESERVED: usize = 1; // one buffer of the right size
pub fn reserved() -> Vec<u64> {
    let mut list = Vec::with_capacity(10);
    for n in 0..10 {
        list.push(n);
    }
    list
}

pub const COLLECTED: usize = 1; // the range knows its length, and map keeps it
pub fn collected() -> Vec<u64> {
    (0..1000).map(|n| n * n).collect()
}

pub const CLONED: usize = 6; // one list and two texts, and all of it again
pub fn cloned() -> usize {
    let names = vec!["Ada".to_string(), "Grace".to_string()];
    let copy = names.clone();
    copy.len()
}

pub const SHARED: usize = 1; // cloning an Arc only adds 1 to a counter
pub fn shared() -> [Arc<str>; 3] {
    let name: Arc<str> = Arc::from("Ada");
    [name.clone(), name.clone(), name]
}

pub const NEW_STRING_PER_LINE: usize = 100; // one per round
pub fn new_string_per_line() -> usize {
    let mut total = 0;
    for _ in 0..100 {
        let line = "GET /".to_string();
        total += line.len();
    }
    total
}

pub const REUSED_STRING: usize = 1; // clear() keeps the buffer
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
