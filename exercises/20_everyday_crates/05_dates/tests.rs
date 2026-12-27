use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use dates::{is_expired, nights, payment_day};

fn day(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

fn utc(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

fn local(text: &str) -> DateTime<FixedOffset> {
    text.parse().unwrap()
}

#[test]
fn payments_on_a_normal_day() {
    let start = day("2024-11-15");
    assert_eq!(payment_day(start, 0), start);
    assert_eq!(payment_day(start, 1), day("2024-12-15"));
    assert_eq!(payment_day(start, 2), day("2025-01-15"), "over the end of the year");
}

#[test]
fn payments_at_the_end_of_the_month() {
    let start = day("2025-01-31");
    assert_eq!(payment_day(start, 1), day("2025-02-28"));
    assert_eq!(
        payment_day(start, 2),
        day("2025-03-31"),
        "March has 31 days. One short month must not move all later payments"
    );
    assert_eq!(payment_day(day("2023-08-30"), 6), day("2024-02-29"), "2024 is a leap year");
}

#[test]
fn a_voucher_from_our_own_time_zone() {
    let voucher = "2025-06-30T12:00:00+00:00";
    assert!(!is_expired(voucher, utc("2025-06-30T11:59:59Z")).unwrap());
    assert!(is_expired(voucher, utc("2025-06-30T12:00:00Z")).unwrap());
}

#[test]
fn a_voucher_from_another_time_zone() {
    // 23:59:59 in Berlin is 21:59:59 UTC.
    let berlin = "2025-06-30T23:59:59+02:00";
    assert!(!is_expired(berlin, utc("2025-06-30T21:59:58Z")).unwrap());
    assert!(
        is_expired(berlin, utc("2025-06-30T22:30:00Z")).unwrap(),
        "in Berlin it is already 00:30 on the first of July"
    );
    // 23:59:59 in New York is 03:59:59 UTC on the next day.
    let new_york = "2025-06-30T23:59:59-04:00";
    assert!(
        !is_expired(new_york, utc("2025-07-01T03:00:00Z")).unwrap(),
        "in New York it is only 23:00, so the voucher is still good"
    );
}

#[test]
fn an_unclear_time_is_an_error() {
    assert!(is_expired("2025-06-30T23:59:59", utc("2025-01-01T00:00:00Z")).is_err(), "no offset, so which moment is it?");
    assert!(is_expired("tomorrow", utc("2025-01-01T00:00:00Z")).is_err());
}

#[test]
fn nights_of_a_long_stay() {
    assert_eq!(nights(local("2025-05-01T15:00:00+02:00"), local("2025-05-04T16:00:00+02:00")), 3);
}

#[test]
fn late_arrival_and_early_departure() {
    assert_eq!(
        nights(local("2025-05-01T22:00:00+02:00"), local("2025-05-02T08:00:00+02:00")),
        1,
        "10 hours are less than a day, but the guest slept one night"
    );
    assert_eq!(nights(local("2025-05-01T09:00:00+02:00"), local("2025-05-01T20:00:00+02:00")), 0);
}

#[test]
fn midnight_is_the_one_of_the_hotel() {
    // In UTC, 00:30 and 23:00 are on the same day.
    assert_eq!(nights(local("2025-05-02T00:30:00+02:00"), local("2025-05-02T23:00:00+02:00")), 0, "one day in the hotel");
}
