// drop_order: When does it end?
//
// When a value goes away, Rust calls its `drop` method. That closes files, gives
// locks back and frees memory. So it matters when it happens:
//
//     - local variables: in reverse order, the last one first
//     - a struct: first its own `drop`, then its fields from top to bottom
//     - a value that was moved: when its new owner goes away
//     - `drop(x)` ends it now
//
// `Noisy` writes its name into a log when it is dropped.
//
// YOUR TASK: what is in the log after each puzzle? Write the names with spaces
// between them, like "a b end". Work it out in your head first. Leave the
// puzzles as they are.
//
// Check it:  cargo run -- check drop_order
// Stuck?     cargo run -- hint drop_order

use std::cell::RefCell;

pub const ANSWER_1: &str = "?";
pub const ANSWER_2: &str = "?";
pub const ANSWER_3: &str = "?";
pub const ANSWER_4: &str = "?";
pub const ANSWER_5: &str = "?";
pub const ANSWER_6: &str = "?";

pub type Log = RefCell<Vec<&'static str>>;

pub struct Noisy<'a> {
    name: &'static str,
    log: &'a Log,
}

impl Drop for Noisy<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

fn noisy<'a>(name: &'static str, log: &'a Log) -> Noisy<'a> {
    Noisy { name, log }
}

/// Three variables.
pub fn puzzle_1(log: &Log) {
    let _a = noisy("a", log);
    let _b = noisy("b", log);
    let _c = noisy("c", log);
    log.borrow_mut().push("end");
}

pub struct Car<'a> {
    _engine: Noisy<'a>,
    _wheels: Noisy<'a>,
    log: &'a Log,
}

impl Drop for Car<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push("car");
    }
}

/// A struct with a `drop` of its own, and fields that have one too.
pub fn puzzle_2(log: &Log) {
    let _car = Car { log, _wheels: noisy("wheels", log), _engine: noisy("engine", log) };
    log.borrow_mut().push("end");
}

/// `_` is not a variable. `_b` is one.
pub fn puzzle_3(log: &Log) {
    let _ = noisy("a", log);
    let _b = noisy("b", log);
    log.borrow_mut().push("end");
}

/// The same name twice.
pub fn puzzle_4(log: &Log) {
    let _x = noisy("a", log);
    let _x = noisy("b", log);
    log.borrow_mut().push("end");
}

/// One variable gets a new value.
pub fn puzzle_5(log: &Log) {
    let mut x = noisy("a", log);
    log.borrow_mut().push("middle");
    x.log = log; // only a field, the value stays
    x = noisy("b", log);
    log.borrow_mut().push("end");
    drop(x);
}

/// Moving into a vector.
pub fn puzzle_6(log: &Log) {
    let a = noisy("a", log);
    let _b = noisy("b", log);
    let c = noisy("c", log);
    let _list = vec![a, c];
    log.borrow_mut().push("end");
}
