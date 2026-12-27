use panic_or_result::{page_count, parse_age, parse_size};

#[test]
fn good_ages() {
    assert_eq!(parse_age("42"), Ok(42));
    assert_eq!(parse_age(" 7 "), Ok(7));
    assert_eq!(parse_age("0"), Ok(0), "babies have an age too");
    assert_eq!(parse_age("150"), Ok(150));
}

#[test]
fn bad_ages_are_errors_and_not_crashes() {
    for input in ["", "forty", "-1", "151", "200", "999", " 4 2 "] {
        assert_eq!(
            parse_age(input),
            Err(format!("\"{input}\" is not a valid age")),
            "a typo of a user must never stop the program"
        );
    }
}

#[test]
fn good_sizes() {
    assert_eq!(parse_size("80x24"), Ok((80, 24)));
}

#[test]
fn bad_sizes_are_errors_and_not_crashes() {
    for input in ["", "80", "80x", "x24", "axb", "80x24x3", "80x70000"] {
        assert_eq!(
            parse_size(input),
            Err(format!("\"{input}\" is not a size like 80x24")),
            "a broken settings file must never stop the program"
        );
    }
}

#[test]
fn pages() {
    assert_eq!(page_count(0, 10), 0);
    assert_eq!(page_count(10, 10), 1);
    assert_eq!(page_count(11, 10), 2, "the last page may be half empty");
}

#[test]
#[should_panic(expected = "per_page")]
fn zero_per_page_is_a_bug_in_our_code() {
    page_count(100, 0);
}
