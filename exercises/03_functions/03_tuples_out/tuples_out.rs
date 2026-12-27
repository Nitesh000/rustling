// tuples_out: More than one result
//
// A function returns one value. When you need two, put them into a tuple, a
// small group of values in round brackets:
//
//     fn half_and_double(n: u32) -> (u32, u32) {
//         (n / 2, n * 2)
//     }
//
// The caller can take it apart again:
//
//     let (half, double) = half_and_double(10);
//
// Tuples can be parameters too, and `pair.0` is the first part of `pair`.
//
// Useful for this exercise: 17 / 5 is 3, and 17 % 5 is the rest, 2.
//
// YOUR TASK: write the three functions.
//
// Check it:  cargo run -- check tuples_out
// Stuck?     cargo run -- hint tuples_out

/// Splits a bill between `people` (never 0). Returns what each of them pays, and
/// the cents that are left over.
pub fn split_bill(cents: u32, people: u32) -> (u32, u32) {
    // TODO
    todo!("split {cents} cents between {people} people")
}

/// Turns seconds into (hours, minutes, seconds), like on a stopwatch.
pub fn to_clock(total_seconds: u32) -> (u32, u32, u32) {
    // TODO
    todo!("hours, minutes and seconds of {total_seconds}")
}

/// How many minutes does a trip take? Both times are (hour, minute) on a clock
/// with 24 hours. A trip takes less than a day, but it may go past midnight.
pub fn trip_minutes(start: (u32, u32), end: (u32, u32)) -> u32 {
    let (start_hour, start_minute) = start;
    let (end_hour, end_minute) = end;
    // TODO: this only works when both times are in the same hour.
    let _ = (start_hour, end_hour);
    end_minute - start_minute
}
