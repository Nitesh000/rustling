use quorums::*;
use std::fmt::Debug;

/// All groups of `size` nodes out of `n`, as bit masks.
fn groups(n: u32, size: u32) -> impl Iterator<Item = u32> + Clone {
    (0..1_u32 << n).filter(move |g| g.count_ones() == size)
}

/// Tries every write group with every read group.
fn always_fresh(n: u32, w: u32, r: u32) -> bool {
    groups(n, w).all(|write| groups(n, r).all(|read| write & read != 0))
}

/// The largest number of dead nodes that leaves enough nodes in every case.
fn may_be_down(n: u32, needed: u32) -> usize {
    let works = |down: u32| groups(n, down).all(|dead| (n - dead.count_ones()) >= needed);
    (0..=n).take_while(|&down| works(down)).last().unwrap() as usize
}

/// N = 5 in groups of 3 and 2: does each side contain a write group?
fn split_brain(w: u32) -> bool {
    [0b00111, 0b11000]
        .iter()
        .all(|side| groups(5, w).any(|g| g & side == g))
}

/// Does a read of `group` return the value that only node 0 has?
fn returns_failed_write(group: u32) -> bool {
    group & 0b001 != 0
}

#[track_caller]
fn check<T: PartialEq + Debug>(question: &str, answer: Option<T>, truth: T) {
    let Some(answer) = answer else {
        panic!("{question}: no answer yet")
    };
    assert!(
        answer == truth,
        "{question}: {answer:?} is not what happens when we try all combinations"
    );
}

#[test]
fn q1_fresh_reads() {
    check("FRESH_3_2_2", FRESH_3_2_2, always_fresh(3, 2, 2));
    check("FRESH_3_1_1", FRESH_3_1_1, always_fresh(3, 1, 1));
    check("FRESH_5_3_2", FRESH_5_3_2, always_fresh(5, 3, 2));
    check("FRESH_3_3_1", FRESH_3_3_1, always_fresh(3, 3, 1));
}

#[test]
fn q2_nodes_that_may_fail() {
    check(
        "DOWN_FOR_WRITES_3_3",
        DOWN_FOR_WRITES_3_3,
        may_be_down(3, 3),
    );
    check("DOWN_MAJORITY_5", DOWN_MAJORITY_5, may_be_down(5, 3));
    check("DOWN_MAJORITY_6", DOWN_MAJORITY_6, may_be_down(6, 4));
}

#[test]
fn q3_a_broken_network() {
    check("SPLIT_BRAIN_W3", SPLIT_BRAIN_W3, split_brain(3));
    check("SPLIT_BRAIN_W2", SPLIT_BRAIN_W2, split_brain(2));
}

#[test]
fn q4_a_failed_write() {
    check(
        "FAILED_WRITE_CAN_APPEAR",
        FAILED_WRITE_CAN_APPEAR,
        groups(3, 2).any(returns_failed_write),
    );
    check(
        "APPEARED_WRITE_STAYS",
        APPEARED_WRITE_STAYS,
        groups(3, 2).all(returns_failed_write),
    );
}
