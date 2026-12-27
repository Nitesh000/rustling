// dates: The calendar is not simple (one possible solution)

use chrono::{DateTime, FixedOffset, Months, NaiveDate, ParseError, Utc};

/// The day of payment number `n` of a monthly subscription. Payment 0 is on
/// the day of the start. If a month is too short, its last day counts.
pub fn payment_day(start: NaiveDate, n: u32) -> NaiveDate {
    // One step from the start. Many small steps would forget the 31st as soon
    // as they pass a short month: 31 Jan, 28 Feb, 28 Mar, ...
    start + Months::new(n)
}

/// Is a voucher expired? `expires_at` looks like "2025-06-30T23:59:59+02:00".
/// At exactly this moment it counts as expired.
pub fn is_expired(expires_at: &str, now: DateTime<Utc>) -> Result<bool, ParseError> {
    // Two DateTime values compare as moments, whatever their offsets are.
    // Every `naive_...` call throws the offset away, so look at it twice.
    Ok(DateTime::parse_from_rfc3339(expires_at)? <= now)
}

/// How many nights does a guest pay for? The hours don't matter.
pub fn nights(check_in: DateTime<FixedOffset>, check_out: DateTime<FixedOffset>) -> i64 {
    // The question is about days in the calendar and not about 24 hours.
    // `date_naive` gives the day at the place of the clock, here the hotel.
    (check_out.date_naive() - check_in.date_naive()).num_days()
}
