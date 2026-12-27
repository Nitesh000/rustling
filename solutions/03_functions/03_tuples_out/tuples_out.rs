// tuples_out: More than one result (one possible solution)

/// Splits a bill between `people` (never 0). Returns what each of them pays, and
/// the cents that are left over.
pub fn split_bill(cents: u32, people: u32) -> (u32, u32) {
    (cents / people, cents % people)
}

/// Turns seconds into (hours, minutes, seconds), like on a stopwatch.
pub fn to_clock(total_seconds: u32) -> (u32, u32, u32) {
    let hours = total_seconds / 3600;
    let minutes = total_seconds % 3600 / 60; // what is left after the full hours
    let seconds = total_seconds % 60;
    (hours, minutes, seconds)
}

/// How many minutes does a trip take? Both times are (hour, minute) on a clock
/// with 24 hours. A trip takes less than a day, but it may go past midnight.
pub fn trip_minutes(start: (u32, u32), end: (u32, u32)) -> u32 {
    let (start_hour, start_minute) = start;
    let (end_hour, end_minute) = end;

    // One unit makes it easy: minutes since midnight.
    let start = start_hour * 60 + start_minute;
    let end = end_hour * 60 + end_minute;

    // A `u32` can't be negative, and `end - start` would crash the program when
    // `end` is smaller. So we look first.
    if end >= start {
        end - start
    } else {
        end + 24 * 60 - start
    }
}
