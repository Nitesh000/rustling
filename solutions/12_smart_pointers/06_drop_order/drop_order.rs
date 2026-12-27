// drop_order: When does it end? (one possible solution)

use std::cell::RefCell;

// Last in, first out.
pub const ANSWER_1: &str = "end c b a";
// The car itself first, while its fields still exist. Then the fields in the
// order of the declaration.
pub const ANSWER_2: &str = "end car engine wheels";
// `let _ = ...` drops the value at once. This is a famous mistake with locks:
// `let _ = mutex.lock()` protects nothing. `let _guard = ...` does.
pub const ANSWER_3: &str = "a end b";
// A hidden variable lives on until the end of the block.
pub const ANSWER_4: &str = "end b a";
// An assignment drops the old value.
pub const ANSWER_5: &str = "middle a end b";
// `_list` is the last variable, so it goes first, with its elements from front
// to back. `a` and `c` moved into it, and have nothing left to drop.
pub const ANSWER_6: &str = "end a c b";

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
