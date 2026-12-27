use std::time::{Duration, Instant, SystemTime};

use clocks::{Cooldown, file_age, show};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn a_file_gets_older() {
    let modified = SystemTime::UNIX_EPOCH + ms(5_000);
    assert_eq!(file_age(modified, modified + ms(1_500)), ms(1_500));
}

#[test]
fn a_file_from_the_future_is_new() {
    let now = SystemTime::UNIX_EPOCH + ms(5_000);
    assert_eq!(file_age(now + ms(1), now), Duration::ZERO, "a wrong clock must not cause a panic");
}

#[test]
fn durations_are_readable() {
    let cases = [
        (0, "0ms"),
        (350, "350ms"),
        (999, "999ms"),
        (1_000, "1.0s"),
        (2_500, "2.5s"),
        (59_990, "59.9s"),
        (60_000, "1m 00s"),
        (185_999, "3m 05s"),
        (3_599_999, "59m 59s"),
        (3_600_000, "1h 00m"),
        (93_784_000, "26h 03m"),
    ];
    for (millis, expected) in cases {
        assert_eq!(show(ms(millis)), expected, "{millis} milliseconds");
    }
}

#[test]
fn the_cooldown_blocks_until_the_pause_is_over() {
    let start = Instant::now();
    let mut dash = Cooldown::new(ms(3_000));
    assert_eq!(dash.remaining(start), Duration::ZERO, "nothing was used yet");
    assert!(dash.try_use(start));
    assert!(!dash.try_use(start + ms(2_999)));
    assert_eq!(dash.remaining(start + ms(1_000)), ms(2_000));
    assert!(dash.try_use(start + ms(3_000)), "the pause is over after exactly 3 seconds");
    assert!(!dash.try_use(start + ms(3_001)), "and now it starts again");
}

#[test]
fn a_refused_try_does_not_extend_the_pause() {
    let start = Instant::now();
    let mut dash = Cooldown::new(ms(3_000));
    assert!(dash.try_use(start));
    assert!(!dash.try_use(start + ms(2_000)));
    assert!(dash.try_use(start + ms(3_500)));
}

#[test]
fn remaining_never_panics() {
    let start = Instant::now();
    let mut dash = Cooldown::new(ms(3_000));
    assert!(dash.try_use(start));
    assert_eq!(dash.remaining(start + ms(9_000)), Duration::ZERO, "long after the pause");
}
