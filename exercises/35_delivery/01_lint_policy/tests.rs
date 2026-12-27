use lint_policy::{count_slow, first_word, label, parse_port};

#[test]
fn ports_are_checked() {
    assert_eq!(parse_port(" 8080\n"), Some(8080));
    assert_eq!(parse_port("65535"), Some(65535));
    assert_eq!(
        parse_port("65616"),
        None,
        "65616 doesn't fit. `as u16` silently made port 80 of it"
    );
    let answer = std::panic::catch_unwind(|| parse_port("http"));
    assert_eq!(answer.ok(), Some(None), "a typo in a settings file must not crash the program");
}

#[test]
fn a_line_may_be_empty() {
    assert_eq!(first_word("  GET /index.html"), "GET");
    let answer = std::panic::catch_unwind(|| first_word("   "));
    assert_eq!(answer.ok(), Some(""), "a blank line has no first word");
}

#[test]
fn slow_times_are_counted() {
    assert_eq!(count_slow(&Vec::from([5, 10, 11, 200]), 10), 2);
    assert_eq!(count_slow(&Vec::new(), 10), 0);
}

#[test]
fn the_label_is_unchanged() {
    let text = label(7, "Ada", "Main St 1", "1010", "Vienna", "Austria", 3, true);
    assert_eq!(text, "#7 Ada, Main St 1, 1010 Vienna, Austria, 3 kg FRAGILE");
    assert!(
        !label(7, "Ada", "Main St 1", "1010", "Vienna", "Austria", 3, false).contains("FRAGILE")
    );
}

#[test]
fn the_policy_is_still_there() {
    let code: String = include_str!("lint_policy.rs")
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    for lint in [
        "unwrap_used",
        "cast_possible_truncation",
        "allow_attributes",
        "allow_attributes_without_reason",
    ] {
        assert!(code.contains(&format!("clippy::{lint}")), "the policy has lost {lint}");
    }
    assert!(!code.contains("[allow("), "use #[expect(..., reason = \"...\")] for an exception");
    assert!(code.matches("expect(").count() == 1, "exactly one place needs an exception");
}
