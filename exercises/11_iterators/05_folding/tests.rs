use folding::{checked_total, coldest_and_warmest, longest_streak, lowest_balance};

#[test]
fn checked_total_notices_an_overflow() {
    assert_eq!(checked_total(&[100, 250]), Some(350));
    assert_eq!(checked_total(&[]), Some(0));
    assert_eq!(checked_total(&[u32::MAX - 1, 1]), Some(u32::MAX), "this still fits");
    assert_eq!(checked_total(&[u32::MAX, 1]), None, "`sum` would panic here, or even give a wrong total in a release build");
}

#[test]
fn temperatures_can_all_be_below_zero() {
    assert_eq!(coldest_and_warmest(&[-3.5, -10.0, -1.25]), Some((-10.0, -1.25)), "a fold that starts with 0.0 finds a 0.0 that nobody measured");
    assert_eq!(coldest_and_warmest(&[21.0, 30.5]), Some((21.0, 30.5)));
}

#[test]
fn one_temperature_is_both_and_none_is_none() {
    assert_eq!(coldest_and_warmest(&[7.0]), Some((7.0, 7.0)));
    assert_eq!(coldest_and_warmest(&[]), None);
}

fn days(text: &str) -> Vec<bool> {
    text.chars().map(|c| c == 'x').collect()
}

#[test]
fn a_streak_ends_with_a_break() {
    for (text, streak) in [("", 0), ("...", 0), ("x", 1), ("xx.xxx.x", 3), ("xxx.x", 3), (".x.xxxx", 4)] {
        assert_eq!(longest_streak(&days(text)), streak, "for the days {text:?} (x = training)");
    }
}

#[test]
fn the_lowest_balance_can_be_anywhere() {
    assert_eq!(lowest_balance(100, &[-50, -80, 500]), -30, "in the middle");
    assert_eq!(lowest_balance(100, &[50, -20]), 100, "at the start");
    assert_eq!(lowest_balance(100, &[-10, -10]), 80, "at the end");
    assert_eq!(lowest_balance(-5, &[]), -5, "without changes there is only the start");
}
