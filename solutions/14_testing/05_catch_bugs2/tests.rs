// catch_bugs2: Read the promise, test the promise (one possible solution)

use catch_bugs2::parse_span;

#[test]
fn every_unit_has_the_right_size() {
    assert_eq!(parse_span("1s"), Some(1));
    assert_eq!(parse_span("1m"), Some(60));
    assert_eq!(parse_span("1h"), Some(3_600));
    assert_eq!(parse_span("1d"), Some(86_400));
}

#[test]
fn units_add_up() {
    // Four different numbers, so that no two mistakes can cancel each other.
    assert_eq!(parse_span("2d3h4m5s"), Some(2 * 86_400 + 3 * 3_600 + 4 * 60 + 5));
}

#[test]
fn zero_is_a_time_span() {
    assert_eq!(parse_span("0s"), Some(0));
}

#[test]
fn spaces_are_only_allowed_outside() {
    assert_eq!(parse_span("  90s\n"), Some(90));
    assert_eq!(parse_span("1h 30m"), None);
}

#[test]
fn each_unit_appears_once_from_big_to_small() {
    assert_eq!(parse_span("1m1m"), None);
    assert_eq!(parse_span("30m1h"), None);
}

#[test]
fn incomplete_text_is_refused() {
    for text in ["", "   ", "90", "1h30", "h", "1hm", "-5m", "5x"] {
        assert_eq!(parse_span(text), None, "{text:?}");
    }
}

#[test]
fn huge_numbers_are_refused() {
    let max = u64::MAX;
    assert_eq!(parse_span(&format!("{max}s")), Some(max));
    assert_eq!(parse_span(&format!("{max}m")), None, "the multiplication overflows");
    assert_eq!(parse_span(&format!("1m{max}s")), None, "the sum overflows");
    assert_eq!(parse_span("99999999999999999999s"), None, "more than a u64 can hold");
}
