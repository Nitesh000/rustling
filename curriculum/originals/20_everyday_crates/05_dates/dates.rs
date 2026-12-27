// dates: The calendar is not simple
//
// `chrono` has a type for each kind of time, and choosing the right one avoids
// most bugs:
//
//     NaiveDate                2025-01-31, a day in the calendar
//     NaiveDateTime            a day and a clock time, but where on earth?
//     DateTime<Utc>            one exact moment, good for storing
//     DateTime<FixedOffset>    one exact moment, as a clock somewhere shows it
//
// Code that depends on the time takes `now` as a parameter. A call to
// `Utc::now()` in the middle can't be tested.
//
// YOUR TASK: customers complain about all three functions, although each one
// passed a test with "normal" dates. Find out why, and repair them.
//
// Check it:  cargo run -- check dates
// Stuck?     cargo run -- hint dates

use chrono::{DateTime, FixedOffset, Months, NaiveDate, ParseError, Utc};

/// The day of payment number `n` of a monthly subscription. Payment 0 is on
/// the day of the start. If a month is too short, its last day counts.
pub fn payment_day(start: NaiveDate, n: u32) -> NaiveDate {
    let mut day = start;
    for _ in 0..n {
        day = day + Months::new(1);
    }
    day
}

/// Is a voucher expired? `expires_at` looks like "2025-06-30T23:59:59+02:00".
/// At exactly this moment it counts as expired.
pub fn is_expired(expires_at: &str, now: DateTime<Utc>) -> Result<bool, ParseError> {
    let expires_at = DateTime::parse_from_rfc3339(expires_at)?;
    Ok(expires_at.naive_local() <= now.naive_utc())
}

/// How many nights does a guest pay for? The hours don't matter.
pub fn nights(check_in: DateTime<FixedOffset>, check_out: DateTime<FixedOffset>) -> i64 {
    (check_out - check_in).num_days()
}
