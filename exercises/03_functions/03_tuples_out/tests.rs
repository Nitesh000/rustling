use tuples_out::{split_bill, to_clock, trip_minutes};

#[test]
fn split_bill_returns_share_and_rest() {
    assert_eq!(
        split_bill(1000, 3),
        (333, 1),
        "10.00 euros for 3 people: 3.33 each, 1 cent left"
    );
    assert_eq!(
        split_bill(1000, 4),
        (250, 0),
        "10.00 euros for 4 people: nothing is left"
    );
    assert_eq!(
        split_bill(2, 5),
        (0, 2),
        "2 cents can't be split between 5 people"
    );
}

#[test]
fn split_bill_loses_no_money() {
    for people in 1..=20 {
        let (share, rest) = split_bill(9999, people);
        assert_eq!(
            share * people + rest,
            9999,
            "all shares and the rest are the bill ({people} people)"
        );
        assert!(
            rest < people,
            "a rest of {rest} is enough for one more cent for {people} people"
        );
    }
}

#[test]
fn to_clock_has_three_parts() {
    assert_eq!(to_clock(59), (0, 0, 59));
    assert_eq!(to_clock(60), (0, 1, 0), "60 seconds are a full minute");
    assert_eq!(
        to_clock(3599),
        (0, 59, 59),
        "one second before the full hour"
    );
    assert_eq!(
        to_clock(3600),
        (1, 0, 0),
        "3600 seconds are a full hour, and no minutes"
    );
    assert_eq!(to_clock(7384), (2, 3, 4));
}

#[test]
fn trip_on_the_same_day() {
    assert_eq!(trip_minutes((9, 15), (9, 50)), 35, "from 9:15 to 9:50");
    assert_eq!(trip_minutes((9, 15), (11, 15)), 120, "from 9:15 to 11:15");
    assert_eq!(
        trip_minutes((9, 50), (10, 5)),
        15,
        "from 9:50 to 10:05 (50 is more than 5)"
    );
    assert_eq!(
        trip_minutes((9, 0), (9, 0)),
        0,
        "start and end are the same"
    );
}

#[test]
fn trip_past_midnight() {
    assert_eq!(
        trip_minutes((23, 30), (0, 10)),
        40,
        "from 23:30 to 0:10 on the next day"
    );
    assert_eq!(
        trip_minutes((12, 0), (11, 59)),
        24 * 60 - 1,
        "one minute less than a day"
    );
}
