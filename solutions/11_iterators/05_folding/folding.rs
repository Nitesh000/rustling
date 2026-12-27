// folding: Many values become one (one possible solution)

/// Adds everything up, or returns `None` if the total doesn't fit into a u32.
pub fn checked_total(cents: &[u32]) -> Option<u32> {
    // `checked_add` returns an Option, and `try_fold` stops at the first None.
    cents.iter().try_fold(0u32, |sum, &c| sum.checked_add(c))
}

/// The lowest and the highest temperature, or `None` without any values.
/// f64 has no `Ord`, so `iter().max()` doesn't work here.
pub fn coldest_and_warmest(celsius: &[f64]) -> Option<(f64, f64)> {
    // `reduce` starts with the first real value and returns None if there is
    // none. So we never have to invent a start value.
    let coldest = celsius.iter().copied().reduce(f64::min)?;
    let warmest = celsius.iter().copied().reduce(f64::max)?;
    Some((coldest, warmest))
}

/// The longest row of days with training: the most `true`s without a break.
pub fn longest_streak(trained: &[bool]) -> u32 {
    // We remember two things: the best streak so far, and the current one.
    let (best, _) = trained.iter().fold((0, 0), |(best, current), &day| {
        let current = if day { current + 1 } else { 0 };
        (best.max(current), current)
    });
    best
}

/// An account starts with `start` cents, and then the changes happen one after
/// the other. Returns the lowest balance that the account ever had, and that
/// includes the start.
pub fn lowest_balance(start: i64, changes: &[i64]) -> i64 {
    let (lowest, _) = changes.iter().fold((start, start), |(lowest, balance), change| {
        let balance = balance + change;
        (lowest.min(balance), balance)
    });
    lowest
}
