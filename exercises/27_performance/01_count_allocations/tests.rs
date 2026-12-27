mod counter;

use count_allocations::*;
use counter::count;

fn check<R>(name: &str, answer: usize, f: impl FnOnce() -> R) {
    let (_result, work) = count(f);
    // Compared like this so that the test doesn't tell the right number.
    let verdict = if answer > work.allocations { "fewer" } else { "more" };
    assert!(answer == work.allocations, "{name}: you said {answer}, but there are {verdict}. Read the function again: which lines need a (bigger) buffer?");
}

#[test]
fn empty_values() {
    check("empty", EMPTY, empty);
}

#[test]
fn a_growing_vec() {
    check("growing", GROWING, growing);
}

#[test]
fn a_reserved_vec() {
    check("reserved", RESERVED, reserved);
}

#[test]
fn a_collected_vec() {
    check("collected", COLLECTED, collected);
}

#[test]
fn a_cloned_vec_of_strings() {
    check("cloned", CLONED, cloned);
}

#[test]
fn a_shared_text() {
    check("shared", SHARED, shared);
}

#[test]
fn a_new_string_per_line() {
    check("new_string_per_line", NEW_STRING_PER_LINE, new_string_per_line);
}

#[test]
fn a_reused_string() {
    check("reused_string", REUSED_STRING, reused_string);
}
