// folding: Many values become one
//
// `fold` walks through all elements and carries a value along, the
// accumulator. You give it the start, and how to go on:
//
//     [1, 2, 3].iter().fold(0, |sum, n| sum + n)    // 0+1, +2, +3 = 6
//
// It has relatives. `reduce` takes the first element as the start, so it
// returns an `Option`. `try_fold` stops early when the closure returns `None`
// or `Err`. `sum`, `max` and `count` are folds that already have a name.
//
// An accumulator can also be a tuple, if you need to remember two things.
//
// YOUR TASK: write the four functions. All of them work with a fold and no
// `mut`, but a different solution is fine too.
//
// Check it:  cargo run -- check folding
// Stuck?     cargo run -- hint folding

/// Adds everything up, or returns `None` if the total doesn't fit into a u32.
pub fn checked_total(cents: &[u32]) -> Option<u32> {
    todo!("add up {cents:?}")
}

/// The lowest and the highest temperature, or `None` without any values.
/// f64 has no `Ord`, so `iter().max()` doesn't work here.
pub fn coldest_and_warmest(celsius: &[f64]) -> Option<(f64, f64)> {
    todo!("find the extremes of {celsius:?}")
}

/// The longest row of days with training: the most `true`s without a break.
pub fn longest_streak(trained: &[bool]) -> u32 {
    todo!("count in {trained:?}")
}

/// An account starts with `start` cents, and then the changes happen one after
/// the other. Returns the lowest balance that the account ever had, and that
/// includes the start.
pub fn lowest_balance(start: i64, changes: &[i64]) -> i64 {
    todo!("start with {start} and apply {changes:?}")
}
